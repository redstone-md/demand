import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { Story } from "@/components/setup/story/story";

export const metadata = { title: "How it works" };

/** The story from the first setup, to watch again. */
export default function TourPage() {
  const t = useTranslations("setup.story");
  const router = useRouter();
  return <Story action={t("close")} onDone={() => router.push("/dashboard")} />;
}
