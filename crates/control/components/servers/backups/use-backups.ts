import {
  backUpServer,
  checkServerBackup,
  listServerSnapshots,
  restoreServer,
  serverBackupJobs,
  type BackupJob,
  type CheckView,
  type SnapshotView,
} from "@volt/api";
import { useCallback, useEffect, useRef, useState } from "react";

/** How often a waiting or running job is polled. */
const POLL_MS = 1500;
/** How often jobs are looked for while none is known to run. */
const IDLE_POLL_MS = 5000;

const active = (job: BackupJob) => job.state === "queued" || job.state === "running";

/**
 * The server's snapshots with their checks, and its jobs. Jobs are polled while one waits or runs; when one
 * ends, the list is read again and `onFinished` runs, so the page can reload the server's state.
 */
export function useBackups(serverId: string, enabled: boolean, onFinished: () => void) {
  const [snapshots, setSnapshots] = useState<SnapshotView[] | null>();
  const [checks, setChecks] = useState<{ all: CheckView[]; broken: CheckView | null }>({ all: [], broken: null });
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string>();
  const [jobs, setJobs] = useState<BackupJob[]>([]);
  const finished = useRef(onFinished);
  finished.current = onFinished;

  const load = useCallback(
    async (fresh: boolean) => {
      if (!enabled) return setSnapshots([]);
      setLoading(true);
      setError(undefined);
      try {
        const { snapshots: list, checks: all, broken } = await listServerSnapshots({ id: serverId, fresh });
        setSnapshots(list ?? null);
        setChecks({ all, broken: broken ?? null });
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : String(failure));
      } finally {
        setLoading(false);
      }
    },
    [serverId, enabled],
  );

  useEffect(() => {
    void load(false);
    void serverBackupJobs({ id: serverId }).then(({ jobs: initial }) => setJobs(initial));
  }, [serverId, load]);

  const running = jobs.some(active);
  const known = useRef(jobs);
  known.current = jobs;
  // Jobs also start without this page, after a stop, so they are polled slowly while none is known to run.
  useEffect(() => {
    const timer = setInterval(
      async () => {
        const next = await serverBackupJobs({ id: serverId }).then(
          (answer) => answer.jobs,
          () => null,
        );
        if (!next) return;
        const ended = next.some(
          (job) => !active(job) && !known.current.some((before) => before.id === job.id && !active(before)),
        );
        setJobs(next);
        if (ended) {
          void load(false);
          finished.current();
        }
      },
      running ? POLL_MS : IDLE_POLL_MS,
    );
    return () => clearInterval(timer);
  }, [running, serverId, load]);

  const track = (job: BackupJob) => setJobs((current) => [...current.filter((known) => known.id !== job.id), job]);
  const backUp = async () => track(await backUpServer({ id: serverId }));
  const restore = async (snapshotId: string) => track(await restoreServer({ id: serverId, snapshotId }));
  const check = async () => track(await checkServerBackup({ id: serverId }));

  return { snapshots, checks, loading, error, refresh: () => load(true), jobs, running, backUp, restore, check };
}
