import type { ReactNode } from "react";
import { HardDrive } from "lucide-react";
import {
  TitleWorkspaceSectionCard,
  TitleWorkspaceSectionHeader,
} from "@/components/views/media-content/title-workspace-primitives";
import { useTranslate } from "@/lib/context/translate-context";

type TitleFilesOnDiskRailProps = {
  children: ReactNode;
  action?: ReactNode;
  footer?: ReactNode;
};

export function TitleFilesOnDiskRail({
  children,
  action,
  footer,
}: TitleFilesOnDiskRailProps) {
  const t = useTranslate();

  return (
    <TitleWorkspaceSectionCard>
      <TitleWorkspaceSectionHeader
        icon={HardDrive}
        title={t("title.files")}
        action={action}
      />
      <div className="border-t border-[var(--scry-line3)] pt-3">{children}</div>
      {footer}
    </TitleWorkspaceSectionCard>
  );
}
