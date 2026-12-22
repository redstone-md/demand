import { ArrowLeft, ArrowRight } from "lucide-react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";

interface FooterProps {
  onBack?: () => void;
  onNext?: () => void;
  /** Nothing was set up on this page: going on skips it. */
  skips?: boolean;
}

/** Back on the left, the way on at the right; it says "Skip" while the page is untouched. */
export function Footer({ onBack, onNext, skips = false }: FooterProps) {
  const t = useTranslations("setup");
  return (
    <>
      {onBack && (
        <Button type="button" variant="ghost" size="lg" className="h-11" onClick={onBack}>
          <ArrowLeft /> {t("back")}
        </Button>
      )}
      {onNext && (
        <Button type="button" variant={skips ? "outline" : "default"} size="lg" className="ml-auto h-11 min-w-36 @max-md/setup:flex-1" onClick={onNext}>
          {skips ? t("skip") : t("next")} <ArrowRight />
        </Button>
      )}
    </>
  );
}
