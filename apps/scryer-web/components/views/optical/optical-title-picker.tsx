import { TitleAutocompletePicker } from "@/components/common/title-autocomplete-picker";
import { useTranslate } from "@/lib/context/translate-context";
import { useFacets } from "@/lib/facets/use-facets";
import { useSessionUser } from "@/lib/hooks/use-auth";
import type { TitleRecord } from "@/lib/types";
import {
  hasLibraryPermission,
  LIBRARY_PERMISSIONS,
} from "@/lib/utils/permissions";

/**
 * The library title a disc is imported into, from the app's title search,
 * limited to visible facets and to libraries the viewer may resolve imports
 * in.
 */
export function OpticalTitlePicker({
  id,
  value,
  valueId = value?.id ?? null,
  onChange,
  disabled,
}: {
  id: string;
  value: TitleRecord | null;
  /** The chosen title when only its id is known: the picker reads the rest. */
  valueId?: string | null;
  onChange: (title: TitleRecord | null) => void;
  disabled: boolean;
}) {
  const t = useTranslate();
  const user = useSessionUser();
  const { isVisible } = useFacets();
  return (
    <TitleAutocompletePicker
      id={id}
      selectedTitle={value}
      selectedTitleId={valueId}
      onSelectedTitleChange={onChange}
      placeholder={t("optical.discImport.titlePlaceholder")}
      ariaLabel={t("optical.discImport.titleHeading")}
      disabled={disabled}
      keepResult={(found) =>
        isVisible(found.facet) &&
        hasLibraryPermission(
          user,
          found.libraryId,
          LIBRARY_PERMISSIONS.resolveImports,
        )
      }
    />
  );
}
