import { create } from "zustand";
import {
  api,
  AppSettings,
  AuthSession,
  DeviceRecord,
  DeviceStatus,
  EarningsSummary,
  HardwareProfile,
  ResourceUtilization,
  SharingConfig,
} from "../api/tauri";

interface AppStore {
  settings: AppSettings | null;
  session: AuthSession | null;
  device: DeviceRecord | null;
  hardware: HardwareProfile | null;
  sharing: SharingConfig | null;
  status: DeviceStatus;
  utilization: ResourceUtilization | null;
  earnings: EarningsSummary | null;
  loading: boolean;
  error: string | null;

  initialize: () => Promise<void>;
  setSession: (session: AuthSession | null) => void;
  setDevice: (device: DeviceRecord | null) => void;
  setHardware: (hardware: HardwareProfile | null) => void;
  setSharing: (sharing: SharingConfig) => void;
  refreshDashboard: () => Promise<void>;
  setError: (error: string | null) => void;
}

export const useAppStore = create<AppStore>((set, get) => ({
  settings: null,
  session: null,
  device: null,
  hardware: null,
  sharing: null,
  status: "offline",
  utilization: null,
  earnings: null,
  loading: true,
  error: null,

  initialize: async () => {
    try {
      const [settings, session, device, sharing, hardware] = await Promise.all([
        api.getSettings(),
        api.getSession(),
        api.getDevice(),
        api.getSharingConfig(),
        api.getHardwareProfile(),
      ]);
      set({ settings, session, device, sharing, hardware, loading: false });
      if (session) {
        await get().refreshDashboard();
      }
    } catch (e) {
      set({ loading: false, error: String(e) });
    }
  },

  setSession: (session) => set({ session }),
  setDevice: (device) => set({ device }),
  setHardware: (hardware) => set({ hardware }),
  setSharing: (sharing) => set({ sharing }),

  refreshDashboard: async () => {
    try {
      const [status, utilization, earnings] = await Promise.all([
        api.getDeviceStatus(),
        api.getUtilization(),
        api.getEarnings(),
      ]);
      set({
        status: status as DeviceStatus,
        utilization,
        earnings,
      });
    } catch {
      // Dashboard refresh is best-effort
    }
  },

  setError: (error) => set({ error }),
}));
