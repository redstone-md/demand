import { useEffect, useState } from "react";
import { useTranslations } from "use-intl";
import { useNavigationPending } from "volt-rs/navigation";

/** A page that comes faster than this needs no sign that it loads. */
const PATIENCE_MS = 140;

/** A beam along the lower edge of the top bar while the next page is on its way. */
export function NavBeam() {
  const t = useTranslations("common");
  const pending = useNavigationPending();
  const [shown, setShown] = useState(false);
  useEffect(() => {
    if (!pending) return setShown(false);
    const timer = setTimeout(() => setShown(true), PATIENCE_MS);
    return () => clearTimeout(timer);
  }, [pending]);
  return (
    <div role="status" className="absolute inset-x-0 -bottom-px h-0.5 overflow-hidden">
      {shown && (
        <>
          <span className="nav-beam block h-full w-1/3" aria-hidden="true" />
          <span className="sr-only">{t("loading")}</span>
        </>
      )}
    </div>
  );
}
