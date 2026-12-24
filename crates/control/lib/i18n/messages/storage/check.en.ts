/** English texts about checks that a server's backups restore. */
export const checkEn = {
  now: "Check now",
  outdated: "The agent on this machine is too old to check whether backups restore; update it.",
  passed: "Checked {when}: the newest backup restores.",
  earlier: "The newest backup is not checked yet. An earlier one restored {when}.",
  never: "Not checked yet. Demand restores the newest backup on trial about once a week, while the server sleeps and its machine is on.",
  broken: "The backups do not restore (checked {when})",
  problems: {
    missing: "Part of the backups is gone from the storage.",
    damaged: "Files of the backups are damaged in the storage.",
    password: "The password this panel keeps does not open the backups.",
    different: "The restored files differ from the backup.",
  },
  advice: {
    missing: "If the storage is a network folder, make sure it is connected. Then make a new backup now: it stores again what is missing. Older ones may not restore.",
    damaged: "Make a new backup now: it stores the damaged data again. Older ones may not restore.",
    password: "Choose another storage under Settings, then make a new backup.",
    different: "Make a new backup now, then check it.",
  },
  backUp: "Back up now",
  badge: "Checked {when}",
  badgeBroken: "Does not restore",
};
