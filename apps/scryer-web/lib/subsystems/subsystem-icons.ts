import {
  Captions,
  FolderCog,
  Layers,
  ListPlus,
  Network,
  Repeat2,
  type LucideIcon,
} from "lucide-react";

import type { Subsystem } from "@/lib/subsystems/subsystems";

/** Each subsystem's icon, the same one its navigation entry uses. */
export const SUBSYSTEM_ICONS: Record<Subsystem, LucideIcon> = {
  SUBTITLES: Captions,
  POSTER_OVERLAYS: Layers,
  TRANSCODING: Repeat2,
  POST_PROCESSING: FolderCog,
  LISTS: ListPlus,
  PROXIES: Network,
};
