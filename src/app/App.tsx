import { VaultManagerPanel } from "./VaultManagerPanel";
import { getVaultManagerStatus, type ManagerStatus } from "../ipc/vault-manager";
import { setVaultContext } from "../ipc/invoke";
import { useEffect, useState } from "react";
import { getAppShellStatus, type AppShellStatusDto } from "../ipc/app-shell";
import { getFoundationStatus, type FoundationStatus } from "../ipc/foundation";
import type { WorkspaceStatusDto } from "../ipc/workspace";
import { parseAppRoute, type NormalPage } from "./routing";
import { t } from "./i18n";
import {
  LoadingShell,
  NormalAppShell,
  RecoveryShell,
  ReviewFocusShell,
  SetupShell,
} from "./shells";

type ConfiguredWorkspace = Extract<WorkspaceStatusDto, { state: "configured" }>;

export function App() {
  const [vaultStatus, setVaultStatus] = useState<ManagerStatus | null>(null);
  const [vaultError, setVaultError] = useState(false);
  const [shell, setShell] = useState<AppShellStatusDto | null>(null);
  const [foundation, setFoundation] = useState<FoundationStatus>({ state: "checking" });
  const [startupUnavailable, setStartupUnavailable] = useState(false);
  const [pathname, setPathname] = useState(window.location.pathname);

  useEffect(() => {
    let active = true;
    getFoundationStatus()
      .then((result) => {
        if (active) setFoundation({ state: "ready", foundation: result });
      })
      .catch(() => {
        if (active) setFoundation({ state: "unavailable" });
      });
    getVaultManagerStatus()
      .then(async (status) => {
        if (!active) return null;
        setVaultStatus(status);
        setVaultContext(status.context);
        if (status.current.state !== "ready") return null;
        return getAppShellStatus().catch(() => {
          if (active) setStartupUnavailable(true);
          return null;
        });
      })
      .then((result) => {
        if (!result) return;
        if (active) {
          setShell(result);
          if (result.state === "normal" && window.location.pathname === "/") {
            window.history.replaceState(null, "", "/home");
            setPathname("/home");
          }
        }
      })
      .catch(() => {
        if (active) setVaultError(true);
      });
    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    const changed = () => {
      setShell(null); setVaultStatus(null); setVaultError(false); setStartupUnavailable(false);
      window.history.replaceState(null, "", "/settings"); setPathname("/settings");
      // Destroy timers, closures and caches from the previous data space.
      window.location.reload();
    };
    window.addEventListener("vault-context-changed", changed);
    return () => window.removeEventListener("vault-context-changed", changed);
  }, []);

  useEffect(() => {
    const syncPathname = () => setPathname(window.location.pathname);
    window.addEventListener("popstate", syncPathname);
    return () => window.removeEventListener("popstate", syncPathname);
  }, []);

  useEffect(() => {
    document.title = `${routeAnnouncement(shell, pathname, startupUnavailable)} · ACM-OS`;
  }, [pathname, shell, startupUnavailable]);

  const navigate = (nextPathname: string, options?: { replace?: boolean }) => {
    if (nextPathname === window.location.pathname) return;
    if (options?.replace) {
      window.history.replaceState(null, "", nextPathname);
    } else {
      window.history.pushState(null, "", nextPathname);
    }
    setPathname(nextPathname);
  };

  if (vaultError || (vaultStatus && vaultStatus.current.state !== "ready")) {
    return <main className="setup-shell"><h1>ACM-OS Workspace</h1><VaultManagerPanel /></main>;
  }
  if (startupUnavailable) {
    return (
      <RecoveryShell
        foundSchemaVersion={null}
        reason="startup_status_unavailable"
        supportedSchemaVersion={null}
      />
    );
  }
  if (!shell) return <LoadingShell />;
  if (shell.state === "recovery") {
    return (
      <RecoveryShell
        foundSchemaVersion={shell.foundSchemaVersion}
        reason={shell.recoveryReason}
        supportedSchemaVersion={shell.supportedSchemaVersion}
      />
    );
  }
  if (shell.state === "setup") {
    return (
      <SetupShell
        foundation={foundation}
        onConfigured={(workspace) => {
          enterNormalShell(workspace, setShell);
          navigate("/home", { replace: true });
        }}
      />
    );
  }

  const route = parseAppRoute(pathname);
  if (route.kind === "review") {
    return (
      <>
        <RouteAnnouncement message={t("nav.review")} />
        <ReviewFocusShell attemptId={route.attemptId} navigate={navigate} />
      </>
    );
  }
  return (
    <>
      <RouteAnnouncement message={routePageLabel(route)} />
      <NormalAppShell
        foundation={foundation}
        key={route.kind === "normal" ? route.page : route.kind === "contestDetail" ? `contest-${route.contestId}` : route.kind === "problemDetail" ? `${route.contestId}-${route.index}` : route.kind === "canonicalProblemDetail" ? `problem-id-${route.problemId}` : route.pathname}
        navigate={navigate}
        route={route}
        workspace={shell.workspace}
      />
    </>
  );
}

function RouteAnnouncement({ message }: { message: string }) {
  return <p aria-atomic="true" aria-live="polite" className="sr-only">{message}</p>;
}

function routeAnnouncement(
  shell: AppShellStatusDto | null,
  pathname: string,
  startupUnavailable: boolean,
): string {
  if (startupUnavailable || shell?.state === "recovery") return t("shell.recovery");
  if (!shell) return t("shell.checkingFacts");
  if (shell.state === "setup") return t("shell.setupWorkspace");
  const route = parseAppRoute(pathname);
  if (route.kind === "review") return t("nav.review");
  return routePageLabel(route);
}

function routePageLabel(route: ReturnType<typeof parseAppRoute>): string {
  if (route.kind === "normal") return normalPageLabel(route.page);
  if (route.kind === "contestDetail") return t("contest.detail");
  if (route.kind === "problemDetail" || route.kind === "canonicalProblemDetail") return t("problem.detail");
  return t("errors.notFound");
}

function normalPageLabel(page: NormalPage): string {
  const labels = {
    home: t("nav.home"),
    today: t("nav.today"),
    calendar: t("nav.calendar"),
    contests: t("nav.contests"),
    problems: t("nav.problems"),
    knowledge: t("nav.knowledge"),
    reward: t("nav.reward"),
    settings: t("nav.settings"),
  };
  return labels[page];
}

function enterNormalShell(
  workspace: ConfiguredWorkspace,
  setShell: (status: AppShellStatusDto) => void,
) {
  setShell({
    state: "normal",
    recoveryReason: null,
    supportedSchemaVersion: null,
    foundSchemaVersion: null,
    workspace,
  });
}
