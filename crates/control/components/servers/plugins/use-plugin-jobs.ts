import { installPlugin, pluginJobs, type InstallPlugin, type PluginJob } from "@volt/api";
import { useCallback, useEffect, useRef, useState } from "react";

/** How often running installs are polled. */
const POLL_MS = 1000;

/**
 * The server's install jobs. While any runs, they are polled every second; each job that ends calls
 * `onFinished` once, even after the dialog that started it closed.
 */
export function usePluginJobs(serverId: string, onFinished: (job: PluginJob) => void) {
  const [jobs, setJobs] = useState<PluginJob[]>([]);
  const seen = useRef(new Set<number>());
  const finished = useRef(onFinished);
  finished.current = onFinished;

  const poll = useCallback(async () => {
    const { jobs: next } = await pluginJobs({ id: serverId });
    setJobs(next);
    for (const job of next) {
      if (job.state !== "running" && !seen.current.has(job.id)) {
        seen.current.add(job.id);
        finished.current(job);
      }
    }
    return next;
  }, [serverId]);

  const running = jobs.some((job) => job.state === "running");
  useEffect(() => {
    // Jobs that ended before the page opened are not reported again.
    void pluginJobs({ id: serverId }).then(({ jobs: initial }) => {
      for (const job of initial) if (job.state !== "running") seen.current.add(job.id);
      // A job started while this request was in flight is kept.
      setJobs((current) => [...initial, ...current.filter((job) => !initial.some((known) => known.id === job.id))]);
    });
  }, [serverId]);

  useEffect(() => {
    if (!running) return;
    const timer = setInterval(() => void poll().catch(() => {}), POLL_MS);
    return () => clearInterval(timer);
  }, [running, poll]);

  /** Starts one install and begins polling. */
  const start = useCallback(
    async (input: Omit<InstallPlugin, "id">) => {
      const job = await installPlugin({ id: serverId, ...input });
      setJobs((current) => [...current.filter((known) => known.id !== job.id), job]);
      return job;
    },
    [serverId],
  );

  const installing = useCallback(
    (projectId: string, slug?: string) =>
      jobs.some((job) => job.state === "running" && (job.project === projectId || job.project === slug)),
    [jobs],
  );

  return { jobs, start, installing };
}
