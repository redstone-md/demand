import { backUpServer, listServerSnapshots, restoreServer, serverBackupJobs, type BackupJob, type SnapshotView } from "@volt/api";
import { useCallback, useEffect, useRef, useState } from "react";

/** How often a waiting or running job is polled. */
const POLL_MS = 1500;

const active = (job: BackupJob) => job.state === "queued" || job.state === "running";

/**
 * The server's snapshots and its snapshot and restore jobs. Jobs are polled while one waits or runs; when one
 * ends, the list is read again and `onFinished` runs, so the page can reload the server's state.
 */
export function useBackups(serverId: string, enabled: boolean, onFinished: () => void) {
  const [snapshots, setSnapshots] = useState<SnapshotView[] | null>();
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
        setSnapshots((await listServerSnapshots({ id: serverId, fresh })).snapshots ?? null);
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
  useEffect(() => {
    if (!running) return;
    const timer = setInterval(async () => {
      const next = await serverBackupJobs({ id: serverId }).then(
        (answer) => answer.jobs,
        () => null,
      );
      if (!next) return;
      setJobs(next);
      if (!next.some(active)) {
        void load(false);
        finished.current();
      }
    }, POLL_MS);
    return () => clearInterval(timer);
  }, [running, serverId, load]);

  const track = (job: BackupJob) => setJobs((current) => [...current.filter((known) => known.id !== job.id), job]);
  const backUp = async () => track(await backUpServer({ id: serverId }));
  const restore = async (snapshotId: string) => track(await restoreServer({ id: serverId, snapshotId }));

  return { snapshots, loading, error, refresh: () => load(true), jobs, running, backUp, restore };
}
