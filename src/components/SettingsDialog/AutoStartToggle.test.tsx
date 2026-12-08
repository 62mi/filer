import { invoke } from "@tauri-apps/api/core";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useSettingsStore } from "../../stores/settingsStore";
import { AutoStartToggle } from "./SettingsDialog";

const mockInvoke = vi.mocked(invoke);

beforeEach(() => {
  mockInvoke.mockReset();
});

afterEach(() => {
  cleanup();
});

describe("AutoStartToggle", () => {
  it("enabled のときチェック済みで、切り替えで autostart_disable を呼ぶ", async () => {
    mockInvoke.mockImplementation(async (cmd: string) =>
      cmd === "autostart_disable" ? "disabled" : "enabled",
    );
    render(<AutoStartToggle />);
    const box = screen.getByRole("checkbox") as HTMLInputElement;
    await waitFor(() => expect(box.checked).toBe(true));
    fireEvent.click(box);
    await waitFor(() => expect(box.checked).toBe(false));
    expect(mockInvoke).toHaveBeenCalledWith("autostart_disable");
    expect(useSettingsStore.getState().autoStart).toBe(false);
  });

  it("disabledByUser のときチェックボックスが無効で注記を表示する", async () => {
    mockInvoke.mockResolvedValue("disabledByUser");
    render(<AutoStartToggle />);
    await waitFor(() => expect(screen.getByRole("checkbox")).toBeDisabled());
    expect(screen.getByText(/スタートアップ|Startup/)).toBeInTheDocument();
  });

  it("disabledByPolicy のときチェックボックスが無効になる", async () => {
    mockInvoke.mockResolvedValue("disabledByPolicy");
    render(<AutoStartToggle />);
    await waitFor(() => expect(screen.getByRole("checkbox")).toBeDisabled());
  });
});
