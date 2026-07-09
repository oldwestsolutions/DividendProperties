import { Shield, Cpu, DollarSign, Lock } from "lucide-react";
import { useNavigate } from "react-router-dom";
import { Button } from "../components/Button";

export function WelcomePage() {
  const navigate = useNavigate();

  return (
    <div className="min-h-full flex flex-col items-center justify-center p-8 animate-fade-in">
      <div className="max-w-lg text-center">
        <div className="w-16 h-16 rounded-2xl bg-dp-accent mx-auto flex items-center justify-center mb-6">
          <Shield className="w-8 h-8 text-black" />
        </div>

        <h1 className="text-3xl font-bold text-dp-text mb-3">
          Welcome to Dividend.properties
        </h1>
        <p className="text-dp-text-muted mb-8 leading-relaxed">
          Transform your computer into dividend-producing digital property.
          Share selected resources, earn verified dividends, and maintain full
          control over your hardware.
        </p>

        <div className="grid grid-cols-3 gap-4 mb-10">
          {[
            { icon: Cpu, label: "Your Hardware" },
            { icon: Lock, label: "Your Control" },
            { icon: DollarSign, label: "Your Earnings" },
          ].map(({ icon: Icon, label }) => (
            <div
              key={label}
              className="flex flex-col items-center gap-2 p-4 rounded-xl bg-dp-surface border border-dp-border"
            >
              <Icon className="w-5 h-5 text-dp-accent" />
              <span className="text-xs text-dp-text-muted">{label}</span>
            </div>
          ))}
        </div>

        <div className="flex flex-col gap-3">
          <Button size="lg" className="w-full" onClick={() => navigate("/onboarding/auth")}>
            Get Started
          </Button>
          <p className="text-xs text-dp-text-muted">
            Nothing runs without your explicit permission. Every action is logged.
          </p>
        </div>
      </div>
    </div>
  );
}
