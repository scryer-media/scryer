import * as React from "react";

import { AddToCatalogDialog } from "@/components/root/add-to-catalog-dialog";
import { RequestMediaDialog } from "@/components/root/request-media-dialog";
import { useSearchContext } from "@/lib/context/search-context";
import {
  addDialogLookups,
  dialogTargetToRender,
  requestDialogLookups,
  type CatalogDialogTarget,
} from "@/lib/utils/catalog-dialog-target";

/** See `dialogTargetToRender`. */
function useDialogTarget(
  target: CatalogDialogTarget | null,
): CatalogDialogTarget | null {
  const [last, setLast] = React.useState(target);
  if (target !== null && target !== last) {
    setLast(target);
  }
  return dialogTargetToRender(target, last);
}

type DialogProps<Component extends React.ElementType> =
  React.ComponentProps<Component>;

/** The Add dialog for `target`, open while there is one. */
export function CatalogAddDialog({
  target,
  catalogConfigLoading,
  onClose,
  onAdd,
}: {
  target: CatalogDialogTarget | null;
  catalogConfigLoading: boolean;
  onClose: () => void;
  onAdd: DialogProps<typeof AddToCatalogDialog>["onAdd"];
}) {
  const search = useSearchContext();
  const shown = useDialogTarget(target);
  if (!shown) return null;
  return (
    <AddToCatalogDialog
      {...addDialogLookups(shown, search)}
      open={target !== null}
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      result={shown.result}
      facet={shown.facet}
      catalogQualityProfileOptions={search.catalogQualityProfileOptions}
      catalogConfigLoading={catalogConfigLoading}
      monitorSpecialsByFacet={search.catalogAddDefaults.monitorSpecials}
      onAdd={onAdd}
    />
  );
}

/** The Request dialog for `target`, open while there is one. */
export function CatalogRequestDialog({
  target,
  onClose,
  onRequest,
}: {
  target: CatalogDialogTarget | null;
  onClose: () => void;
  onRequest: DialogProps<typeof RequestMediaDialog>["onRequest"];
}) {
  const search = useSearchContext();
  const shown = useDialogTarget(target);
  if (!shown) return null;
  return (
    <RequestMediaDialog
      {...requestDialogLookups(shown, search)}
      open={target !== null}
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      result={shown.result}
      facet={shown.facet}
      qualityProfileOptions={search.catalogQualityProfileOptions}
      onRequest={onRequest}
    />
  );
}
