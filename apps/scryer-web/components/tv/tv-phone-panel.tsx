import { useLanding } from "@/components/setup/tv/tv-kit";
import { PairCard } from "@/components/setup/tv/tv-setup-pairing";
import { useTvPairing } from "@/components/setup/tv/use-tv-pairing";
import { useTranslate } from "@/lib/context/translate-context";

import "./tv-phone-panel.css";

const STEPS: ReadonlyArray<readonly [title: string, note: string | null]> = [
  ["tvSetup.phoneStep1", null],
  ["tvSetup.phoneStep2", "tvSetup.phoneStep2Note"],
  ["tvSetup.phoneStep3", "tvSetup.phoneStep3Note"],
];

/** How to go on from a phone or computer: scan the code, or type the address. */
export function TvPhonePanel() {
  const t = useTranslate();
  const { reach } = useTvPairing(true);
  // The one thing to press here comes and goes with what the server says.
  useLanding(`phone:${reach.canAllow}`);
  return (
    <div className="tva-phone">
      <div className="tva-phone-text">
        <h1 className="tvs-h">{t("tvApp.phoneSetup")}</h1>
        <p className="tvs-p">{t("tvApp.phoneSetupNote")}</p>
        <ol className="tvs-numbered">
          {STEPS.map(([title, note], index) => (
            <li key={title}>
              <span className="tvs-number">{index + 1}</span>
              <div>
                <strong>{t(title)}</strong>
                {note ? <p>{t(note)}</p> : null}
              </div>
            </li>
          ))}
        </ol>
      </div>
      <PairCard reach={reach} />
    </div>
  );
}
