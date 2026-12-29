import { OpenLinkOptions, Want, wantConstant } from "@kit.AbilityKit";
import { util } from "@kit.ArkTS";
import { fileIo, fileUri, picker } from "@kit.CoreFileKit";
import pasteboard from "@ohos.pasteboard";
import {
  AsyncPluginBase,
  BridgeCallContext,
  BridgeContextRequirement,
  BridgeTypedValue,
} from "@ohos-rs/ability";

const EMPTY_REQUEST_TYPE = "nearsend.platform.EmptyRequest";
const CLIPBOARD_WRITE_REQUEST_TYPE = "nearsend.platform.ClipboardWriteRequest";
const CLIPBOARD_READ_RESPONSE_TYPE = "nearsend.platform.ClipboardReadResponse";
const ACCEPTED_RESPONSE_TYPE = "nearsend.platform.AcceptedResponse";
const SAVE_FILE_REQUEST_TYPE = "nearsend.platform.SaveFileRequest";
const CACHED_MEDIA_RESPONSE_TYPE = "nearsend.platform.CachedMediaResponse";
const URI_RESPONSE_TYPE = "nearsend.platform.UriResponse";
const OPEN_FILE_REQUEST_TYPE = "nearsend.platform.OpenFileRequest";
const SYSTEM_BAR_THEME_REQUEST_TYPE = "nearsend.platform.SystemBarThemeRequest";

interface ClipboardWriteRequest {
  text: string;
}

interface SaveFileRequest {
  fileName: string;
}

interface OpenFileRequest {
  uri: string;
}

interface SystemBarThemeRequest {
  dark: boolean;
}

class ClipboardReadResponse {
  readonly text: string;

  constructor(text: string) {
    this.text = text;
  }
}

class AcceptedResponse {
  readonly accepted: boolean;

  constructor(accepted: boolean) {
    this.accepted = accepted;
  }
}

class UriResponse {
  readonly uri: string;

  constructor(uri: string) {
    this.uri = uri;
  }
}

function requireEmptyRequest(payload: BridgeTypedValue, action: string): void {
  if (payload.typeName !== EMPTY_REQUEST_TYPE || typeof payload.value !== "object") {
    throw new Error(`${action} requires bridge type ${EMPTY_REQUEST_TYPE}`);
  }
}

function parseClipboardWriteRequest(payload: BridgeTypedValue): ClipboardWriteRequest {
  if (payload.typeName !== CLIPBOARD_WRITE_REQUEST_TYPE || typeof payload.value !== "object") {
    throw new Error(`write-clipboard requires bridge type ${CLIPBOARD_WRITE_REQUEST_TYPE}`);
  }
  const request = payload.value as ClipboardWriteRequest;
  if (typeof request.text !== "string") {
    throw new Error("write-clipboard.text must be a string");
  }
  return request;
}

function parseSaveFileRequest(payload: BridgeTypedValue): SaveFileRequest {
  if (payload.typeName !== SAVE_FILE_REQUEST_TYPE || typeof payload.value !== "object") {
    throw new Error(`pick-save-file requires bridge type ${SAVE_FILE_REQUEST_TYPE}`);
  }
  const request = payload.value as SaveFileRequest;
  if (typeof request.fileName !== "string" || !request.fileName.trim()) {
    throw new Error("pick-save-file.fileName must be non-empty");
  }
  return request;
}

function parseOpenFileRequest(payload: BridgeTypedValue): OpenFileRequest {
  if (payload.typeName !== OPEN_FILE_REQUEST_TYPE || typeof payload.value !== "object") {
    throw new Error(`open-file requires bridge type ${OPEN_FILE_REQUEST_TYPE}`);
  }
  const request = payload.value as OpenFileRequest;
  if (typeof request.uri !== "string" || !request.uri.trim()) {
    throw new Error("open-file.uri must be non-empty");
  }
  return request;
}

function parseSystemBarThemeRequest(payload: BridgeTypedValue): SystemBarThemeRequest {
  if (payload.typeName !== SYSTEM_BAR_THEME_REQUEST_TYPE || typeof payload.value !== "object") {
    throw new Error(`set-system-bar-theme requires bridge type ${SYSTEM_BAR_THEME_REQUEST_TYPE}`);
  }
  const request = payload.value as SystemBarThemeRequest;
  if (typeof request.dark !== "boolean") {
    throw new Error("set-system-bar-theme.dark must be a boolean");
  }
  return request;
}

async function setSystemBarTheme(
  request: SystemBarThemeRequest,
  context: BridgeCallContext,
): Promise<BridgeTypedValue> {
  const mainWindow = context.getWindowStage().getMainWindowSync();
  const contentColor = request.dark ? "#FFFFFF" : "#000000";
  await mainWindow.setWindowSystemBarProperties({
    statusBarColor: "#00000000",
    navigationBarColor: "#00000000",
    statusBarContentColor: contentColor,
    navigationBarContentColor: contentColor,
    enableStatusBarAnimation: false,
    enableNavigationBarAnimation: false,
  });
  ensureActive(context);
  return { typeName: ACCEPTED_RESPONSE_TYPE, value: new AcceptedResponse(true) };
}

function ensureActive(context: BridgeCallContext): void {
  if (!context.isActive()) {
    throw new Error("Ability was destroyed while a NearSend platform call was pending");
  }
}

async function readClipboardText(context: BridgeCallContext): Promise<BridgeTypedValue> {
  try {
    const systemPasteboard = pasteboard.getSystemPasteboard();
    const data = await systemPasteboard.getData();
    ensureActive(context);
    const text = data?.getPrimaryText();
    return {
      typeName: CLIPBOARD_READ_RESPONSE_TYPE,
      value: new ClipboardReadResponse(text ? String(text) : ""),
    };
  } catch (_error) {
    ensureActive(context);
    return {
      typeName: CLIPBOARD_READ_RESPONSE_TYPE,
      value: new ClipboardReadResponse(""),
    };
  }
}

async function writeClipboardText(
  request: ClipboardWriteRequest,
  context: BridgeCallContext,
): Promise<BridgeTypedValue> {
  try {
    const systemPasteboard = pasteboard.getSystemPasteboard();
    const data = pasteboard.createData(pasteboard.MIMETYPE_TEXT_PLAIN, request.text);
    await systemPasteboard.setData(data);
    ensureActive(context);
    return { typeName: ACCEPTED_RESPONSE_TYPE, value: new AcceptedResponse(true) };
  } catch (_error) {
    ensureActive(context);
    return { typeName: ACCEPTED_RESPONSE_TYPE, value: new AcceptedResponse(false) };
  }
}

async function pickSaveFile(
  request: SaveFileRequest,
  context: BridgeCallContext,
): Promise<BridgeTypedValue> {
  try {
    const documentPicker = new picker.DocumentViewPicker();
    const options = new picker.DocumentSaveOptions();
    options.newFileNames = [request.fileName];
    const result = await documentPicker.save(options);
    ensureActive(context);
    return {
      typeName: URI_RESPONSE_TYPE,
      value: new UriResponse(result && result.length > 0 ? result[0] : ""),
    };
  } catch (_error) {
    ensureActive(context);
    return { typeName: URI_RESPONSE_TYPE, value: new UriResponse("") };
  }
}

class CachedMediaResponse {
  readonly path: string;
  readonly name: string;

  constructor(path: string, name: string) {
    this.path = path;
    this.name = name;
  }
}

// Some media providers grant access to the URI without exposing a readable
// POSIX path. Only those items need a temporary copy in the app sandbox.
async function cacheMedia(
  request: OpenFileRequest,
  context: BridgeCallContext,
): Promise<BridgeTypedValue> {
  if (!request.uri.startsWith("file://media/")) {
    throw new Error("Expected a gallery URI");
  }
  const path = context.abilityContext.cacheDir + "/nearsend-" + util.generateRandomUUID();
  const name = new fileUri.FileUri(request.uri).name;
  const source = await fileIo.open(request.uri, fileIo.OpenMode.READ_ONLY);
  try {
    try {
      await fileIo.copyFile(source.fd, path);
    } finally {
      await fileIo.close(source);
    }
    ensureActive(context);
    if (context.isCancelled()) {
      throw new Error("Gallery import cancelled");
    }
    return { typeName: CACHED_MEDIA_RESPONSE_TYPE, value: new CachedMediaResponse(path, name) };
  } catch (error) {
    try {
      await fileIo.unlink(path);
    } catch (_ignored) {}
    throw new Error(`Could not import gallery selection: ${String(error)}`);
  }
}

async function openFile(
  request: OpenFileRequest,
  context: BridgeCallContext,
): Promise<BridgeTypedValue> {
  try {
    const want: Want = {
      action: "ohos.want.action.viewData",
      uri: request.uri,
      flags:
        wantConstant.Flags.FLAG_AUTH_READ_URI_PERMISSION |
        wantConstant.Flags.FLAG_AUTH_WRITE_URI_PERMISSION,
    };
    await context.abilityContext.startAbility(want);
    ensureActive(context);
    return { typeName: ACCEPTED_RESPONSE_TYPE, value: new AcceptedResponse(true) };
  } catch (_error) {
    ensureActive(context);
    return { typeName: ACCEPTED_RESPONSE_TYPE, value: new AcceptedResponse(false) };
  }
}

async function openDirectory(
  request: OpenFileRequest,
  context: BridgeCallContext,
): Promise<BridgeTypedValue> {
  try {
    const options: OpenLinkOptions = {
      parameters: { fileUri: request.uri },
    };
    await context.abilityContext.openLink("filemanager://openDirectory", options);
    ensureActive(context);
    return { typeName: ACCEPTED_RESPONSE_TYPE, value: new AcceptedResponse(true) };
  } catch (_error) {
    ensureActive(context);
    return { typeName: ACCEPTED_RESPONSE_TYPE, value: new AcceptedResponse(false) };
  }
}

export class NearSendPlatformPlugin extends AsyncPluginBase {
  readonly id = "nearsend.platform";
  readonly requires: BridgeContextRequirement[] = ["ability"];

  async invokeAsync(
    action: string,
    payload: BridgeTypedValue,
    context: BridgeCallContext,
  ): Promise<BridgeTypedValue> {
    if (!context.isActive()) {
      throw new Error("NearSend platform plugin is not active");
    }

    switch (action) {
      case "set-system-bar-theme":
        return await setSystemBarTheme(parseSystemBarThemeRequest(payload), context);
      case "read-clipboard":
        requireEmptyRequest(payload, action);
        return await readClipboardText(context);
      case "write-clipboard":
        return await writeClipboardText(parseClipboardWriteRequest(payload), context);
      case "pick-save-file":
        return await pickSaveFile(parseSaveFileRequest(payload), context);
      case "cache-media":
        return await cacheMedia(parseOpenFileRequest(payload), context);
      case "open-file":
        return await openFile(parseOpenFileRequest(payload), context);
      case "open-directory":
        return await openDirectory(parseOpenFileRequest(payload), context);
      default:
        throw new Error(`Unsupported nearsend.platform action '${action}'`);
    }
  }
}
