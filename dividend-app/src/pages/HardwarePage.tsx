import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { Cpu, HardDrive, MemoryStick, Monitor, Wifi } from "lucide-react";
import { Button } from "../components/Button";
import { Card } from "../components/Card";
import { api } from "../api/tauri";
import { useAppStore } from "../stores/appStore";
import { formatBytes } from "../lib/utils";

export function HardwarePage() {
  const navigate = useNavigate();
  const { hardware, setHardware } = useAppStore();
  const [detecting, setDetecting] = useState(false);
  const [benchmarking, setBenchmarking] = useState(false);
  const [score, setScore] = useState<number | null>(hardware?.benchmark_score ?? null);

  useEffect(() => {
    if (!hardware) {
      detect();
    }
  }, []);

  const detect = async () => {
    setDetecting(true);
    try {
      const profile = await api.detectHardware();
      setHardware(profile);
    } finally {
      setDetecting(false);
    }
  };

  const benchmark = async () => {
    setBenchmarking(true);
    try {
      const s = await api.runBenchmark();
      setScore(s);
      if (hardware) {
        setHardware({ ...hardware, benchmark_score: s });
      }
    } finally {
      setBenchmarking(false);
    }
  };

  if (!hardware && detecting) {
    return (
      <div className="min-h-full flex items-center justify-center">
        <div className="text-center">
          <div className="w-8 h-8 border-2 border-dp-accent border-t-transparent rounded-full animate-spin mx-auto mb-4" />
          <p className="text-dp-text-muted">Detecting hardware...</p>
        </div>
      </div>
    );
  }

  if (!hardware) return null;

  return (
    <div className="min-h-full p-8 max-w-3xl mx-auto animate-fade-in">
      <h2 className="text-xl font-semibold text-dp-text mb-1">Hardware Detection</h2>
      <p className="text-sm text-dp-text-muted mb-6">
        We detected the following resources on your device. No personal data is collected.
      </p>

      <div className="space-y-4 mb-6">
        <Card>
          <div className="flex items-center gap-3 mb-3">
            <Cpu className="w-5 h-5 text-dp-accent" />
            <span className="font-medium text-sm">CPU</span>
          </div>
          <div className="grid grid-cols-2 gap-2 text-sm">
            <div className="text-dp-text-muted">Model</div>
            <div className="text-dp-text truncate">{hardware.cpu.model}</div>
            <div className="text-dp-text-muted">Cores / Threads</div>
            <div className="text-dp-text">{hardware.cpu.cores} / {hardware.cpu.threads}</div>
            <div className="text-dp-text-muted">Architecture</div>
            <div className="text-dp-text">{hardware.cpu.architecture}</div>
          </div>
        </Card>

        <Card>
          <div className="flex items-center gap-3 mb-3">
            <MemoryStick className="w-5 h-5 text-dp-accent" />
            <span className="font-medium text-sm">Memory</span>
          </div>
          <div className="grid grid-cols-2 gap-2 text-sm">
            <div className="text-dp-text-muted">Total RAM</div>
            <div className="text-dp-text">{formatBytes(hardware.memory.total_bytes)}</div>
            <div className="text-dp-text-muted">Available</div>
            <div className="text-dp-text">{formatBytes(hardware.memory.available_bytes)}</div>
          </div>
        </Card>

        {hardware.gpus.map((gpu, i) => (
          <Card key={i}>
            <div className="flex items-center gap-3 mb-3">
              <Monitor className="w-5 h-5 text-dp-accent" />
              <span className="font-medium text-sm">GPU</span>
            </div>
            <div className="grid grid-cols-2 gap-2 text-sm">
              <div className="text-dp-text-muted">Model</div>
              <div className="text-dp-text">{gpu.model}</div>
              <div className="text-dp-text-muted">Vendor</div>
              <div className="text-dp-text">{gpu.vendor}</div>
            </div>
          </Card>
        ))}

        {hardware.storage.map((disk, i) => (
          <Card key={i}>
            <div className="flex items-center gap-3 mb-3">
              <HardDrive className="w-5 h-5 text-dp-accent" />
              <span className="font-medium text-sm">Storage — {disk.drive_type.toUpperCase()}</span>
            </div>
            <div className="grid grid-cols-2 gap-2 text-sm">
              <div className="text-dp-text-muted">Capacity</div>
              <div className="text-dp-text">{formatBytes(disk.total_bytes)}</div>
              <div className="text-dp-text-muted">Free</div>
              <div className="text-dp-text">{formatBytes(disk.available_bytes)}</div>
            </div>
          </Card>
        ))}

        <Card>
          <div className="flex items-center gap-3 mb-3">
            <Wifi className="w-5 h-5 text-dp-accent" />
            <span className="font-medium text-sm">Network & OS</span>
          </div>
          <div className="grid grid-cols-2 gap-2 text-sm">
            <div className="text-dp-text-muted">OS</div>
            <div className="text-dp-text">{hardware.os.name} {hardware.os.version}</div>
            <div className="text-dp-text-muted">Interfaces</div>
            <div className="text-dp-text">{hardware.network.interfaces.length} detected</div>
          </div>
        </Card>
      </div>

      <div className="flex items-center gap-4 mb-6">
        <Button variant="secondary" onClick={benchmark} loading={benchmarking}>
          Run Benchmark
        </Button>
        {score !== null && (
          <span className="text-sm text-dp-accent">Benchmark score: {score.toLocaleString()}</span>
        )}
      </div>

      <Button size="lg" onClick={() => navigate("/onboarding/configure")}>
        Continue
      </Button>
    </div>
  );
}
