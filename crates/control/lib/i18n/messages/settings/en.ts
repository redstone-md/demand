/** English texts of the account settings page. */
export const settingsEn = {
  title: "Settings",
  lead: "Your profile, sign-in methods and devices.",
  profile: {
    title: "Profile",
    text: "How other people see you.",
    name: "Name",
    image: "Avatar URL",
    submit: "Save profile",
  },
  password: {
    title: "Password",
    change: "Changing it signs out your other devices.",
    add: "Add a password to sign in with your email too.",
    current: "Current password",
    new: "New password",
    submitChange: "Change password",
    submitSet: "Set password",
  },
  providers: {
    title: "Sign-in methods",
    text: "Providers you can sign in with.",
    none: "No OAuth provider is configured. Set GITHUB_CLIENT_ID and friends in .env.",
    linked: "linked",
    link: "Link",
    unlink: "Unlink",
  },
  devices: {
    title: "Devices",
    text: "Revoking a device signs it out on its next request.",
    signedIn: "Signed in {time} UTC",
    current: "this device",
    revoke: "Revoke",
    revokeOthers: "Sign out other devices",
  },
  delete: {
    title: "Delete account",
    text: "This removes your account, sessions and linked providers.",
    confirm: "Type {email} to confirm",
    submit: "Delete my account",
  },
};
