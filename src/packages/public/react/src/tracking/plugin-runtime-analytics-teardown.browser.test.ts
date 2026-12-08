import { browserStorage } from "@interfere/test-config/browser-storage";
import { EventType } from "@rrweb/types";
import { record } from "rrweb";

import {
  rageClickWindow,
  startRecordingPluginRuntime,
} from "../../test/fixtures/plugin/runtime.test-utils.js";
import { pluginTransport } from "../../test/fixtures/plugin/runtime-transport.js";
import { expect, test, vi } from "vitest";

import { DeviceManager } from "./device.js";

test("analytics remote teardown leaves replay recording", async () => {
  const cause = "remote";

  const { kernel, runtime, exporter, target } =
    await startRecordingPluginRuntime({
      device: new DeviceManager(),
      devicePlugin: true,
    });

  await expect.poll(() => record.mirror.getId(target)).toBeGreaterThan(-1);

  target.click();

  target.click();

  target.click();

  await rageClickWindow();

  expect(exporter.getFinishedSpans()).toHaveLength(1);

  const deviceId = kernel.device.getDeviceId();

  expect(deviceId).toStrictEqual(expect.any(String));
  expect(localStorage.getItem("interfere:device_id")).toBe(deviceId);

  expect(browserStorage.cookies.get("interfere_did")).toBe(deviceId);

  record.addCustomEvent("before-analytics-stop", cause);

  const actions = {
    remote: () =>
      runtime.applyRemoteConfig({ rageClick: false, device: false }),
  };

  actions[cause]();

  expect(kernel.device.getDeviceId()).toBe(deviceId);

  expect(localStorage.getItem("interfere:device_id")).toBe(deviceId);

  expect(browserStorage.cookies.get("interfere_did")).toBe(deviceId);

  target.click();

  target.click();

  target.click();

  await rageClickWindow();

  expect(exporter.getFinishedSpans()).toHaveLength(1);

  record.addCustomEvent("after-analytics-stop", cause);

  await vi.advanceTimersByTimeAsync(10_000);

  const expectedUploads = 2;

  await pluginTransport.uploadsReached(expectedUploads);

  expect(pluginTransport.uploads).toHaveLength(expectedUploads);

  expect(
    pluginTransport.uploads.flatMap((upload) => upload.events),
  ).toStrictEqual(
    expect.arrayContaining([
      expect.objectContaining({
        type: EventType.Custom,
        data: { tag: "before-analytics-stop", payload: cause },
      }),
      expect.objectContaining({
        type: EventType.Custom,
        data: { tag: "after-analytics-stop", payload: cause },
      }),
    ]),
  );
});
