import { useEffect } from "react";
import { BrowserRouter, Navigate, Route, Routes } from "react-router-dom";
import { useAppStore } from "./stores/appStore";
import { AppLayout } from "./layouts/AppLayout";
import { WelcomePage } from "./pages/WelcomePage";
import { AuthPage } from "./pages/AuthPage";
import { HardwarePage } from "./pages/HardwarePage";
import { ConfigurePage } from "./pages/ConfigurePage";
import { DashboardPage } from "./pages/DashboardPage";
import { DevicePage } from "./pages/DevicePage";
import { WorkloadsPage } from "./pages/WorkloadsPage";
import { AuditPage } from "./pages/AuditPage";
import { HistoryPage } from "./pages/HistoryPage";
import { SettingsPage } from "./pages/SettingsPage";

function OnboardingGuard({ children }: { children: React.ReactNode }) {
  const { settings, session, loading } = useAppStore();

  if (loading) {
    return (
      <div className="h-full flex items-center justify-center">
        <div className="w-8 h-8 border-2 border-dp-accent border-t-transparent rounded-full animate-spin" />
      </div>
    );
  }

  if (settings?.onboarding_complete && session) {
    return <Navigate to="/dashboard" replace />;
  }

  if (!session) {
    return <Navigate to="/onboarding/auth" replace />;
  }

  return <>{children}</>;
}

function AppGuard({ children }: { children: React.ReactNode }) {
  const { settings, session, loading } = useAppStore();

  if (loading) {
    return (
      <div className="h-full flex items-center justify-center">
        <div className="w-8 h-8 border-2 border-dp-accent border-t-transparent rounded-full animate-spin" />
      </div>
    );
  }

  if (!session) {
    return <Navigate to="/" replace />;
  }

  if (!settings?.onboarding_complete) {
    return <Navigate to="/onboarding/hardware" replace />;
  }

  return <>{children}</>;
}

export default function App() {
  const initialize = useAppStore((s) => s.initialize);

  useEffect(() => {
    initialize();
  }, [initialize]);

  return (
    <BrowserRouter>
      <Routes>
        <Route path="/" element={<WelcomePage />} />

        <Route path="/onboarding/auth" element={<AuthPage />} />
        <Route
          path="/onboarding/hardware"
          element={
            <OnboardingGuard>
              <HardwarePage />
            </OnboardingGuard>
          }
        />
        <Route
          path="/onboarding/configure"
          element={
            <OnboardingGuard>
              <ConfigurePage />
            </OnboardingGuard>
          }
        />

        <Route
          element={
            <AppGuard>
              <AppLayout />
            </AppGuard>
          }
        >
          <Route path="/dashboard" element={<DashboardPage />} />
          <Route path="/device" element={<DevicePage />} />
          <Route path="/workloads" element={<WorkloadsPage />} />
          <Route path="/audit" element={<AuditPage />} />
          <Route path="/history" element={<HistoryPage />} />
          <Route path="/settings" element={<SettingsPage />} />
        </Route>

        <Route path="*" element={<Navigate to="/" replace />} />
      </Routes>
    </BrowserRouter>
  );
}
