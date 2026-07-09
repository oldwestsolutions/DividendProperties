import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { Button } from "../components/Button";
import { Card } from "../components/Card";
import { api } from "../api/tauri";
import { useAppStore } from "../stores/appStore";

export function AuthPage() {
  const navigate = useNavigate();
  const setSession = useAppStore((s) => s.setSession);
  const setError = useAppStore((s) => s.setError);

  const [mode, setMode] = useState<"signin" | "signup">("signin");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [name, setName] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setLocalError] = useState<string | null>(null);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setLocalError(null);
    try {
      const session =
        mode === "signin"
          ? await api.login(email, password)
          : await api.register(email, password, name);
      setSession(session);
      navigate("/onboarding/hardware");
    } catch (err) {
      const msg = String(err);
      setLocalError(msg);
      setError(msg);
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="min-h-full flex items-center justify-center p-8">
      <Card className="w-full max-w-md animate-fade-in">
        <h2 className="text-xl font-semibold text-dp-text mb-1">
          {mode === "signin" ? "Sign In" : "Create Account"}
        </h2>
        <p className="text-sm text-dp-text-muted mb-6">
          {mode === "signin"
            ? "Sign in to your Dividend.properties account"
            : "Create an account to start earning dividends"}
        </p>

        <form onSubmit={handleSubmit} className="space-y-4">
          {mode === "signup" && (
            <div>
              <label className="text-xs text-dp-text-muted block mb-1.5">Name</label>
              <input
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                className="w-full px-3 py-2 rounded-lg bg-dp-bg border border-dp-border text-dp-text text-sm focus:outline-none focus:border-dp-accent"
                required
              />
            </div>
          )}
          <div>
            <label className="text-xs text-dp-text-muted block mb-1.5">Email</label>
            <input
              type="email"
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              className="w-full px-3 py-2 rounded-lg bg-dp-bg border border-dp-border text-dp-text text-sm focus:outline-none focus:border-dp-accent"
              required
            />
          </div>
          <div>
            <label className="text-xs text-dp-text-muted block mb-1.5">Password</label>
            <input
              type="password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              className="w-full px-3 py-2 rounded-lg bg-dp-bg border border-dp-border text-dp-text text-sm focus:outline-none focus:border-dp-accent"
              required
              minLength={8}
            />
          </div>

          {error && (
            <p className="text-sm text-dp-danger">{error}</p>
          )}

          <Button type="submit" className="w-full" loading={loading}>
            {mode === "signin" ? "Sign In" : "Create Account"}
          </Button>
        </form>

        <p className="text-sm text-dp-text-muted text-center mt-4">
          {mode === "signin" ? "Don't have an account?" : "Already have an account?"}{" "}
          <button
            type="button"
            className="text-dp-accent hover:underline"
            onClick={() => setMode(mode === "signin" ? "signup" : "signin")}
          >
            {mode === "signin" ? "Sign up" : "Sign in"}
          </button>
        </p>
      </Card>
    </div>
  );
}
