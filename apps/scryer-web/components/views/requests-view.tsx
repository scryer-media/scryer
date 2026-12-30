import { Hint } from "@/components/common/hint";
import * as React from "react";
import { Link } from "react-router";
import { PageHeader } from "@/components/common/page-header";
import { PageTabStrip } from "@/components/common/page-tab-strip";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { AuthenticatedAvatar } from "@/components/common/authenticated-avatar";
import {
  BookOpen,
  Check,
  CircleCheck,
  Clock,
  History,
  Inbox,
  Languages,
  PanelRightOpen,
  RefreshCw,
  ScrollText,
  SlidersVertical,
  Timer,
  User,
  Edit,
  Save,
  Undo2,
  XCircle,
  X,
} from "lucide-react";

import {
  AnidbExternalLink,
  AnilistExternalLink,
  ImdbExternalLink,
  MalExternalLink,
  TmdbExternalLink,
  TvdbMovieExternalLink,
  TvdbSeriesExternalLink,
} from "@/components/common/external-media-links";
import { TitleRatingsDisplay } from "@/components/common/title-ratings-display";
import { LibraryMultiSelect } from "@/components/common/library-multi-select";
import { MonitorSelectionPicker } from "@/components/common/monitor-selection-picker";
import { TitleTagsPicker } from "@/components/common/title-tags-picker";
import { CatalogAudioLanguageFields } from "@/components/common/catalog-audio-language-fields";
import { NewTitleQualityProfilesFields } from "@/components/common/new-title-quality-profiles-fields";
import {
  approvalAudioLanguageOverrides,
  catalogAudioLanguageDraftFrom,
  INHERIT_CATALOG_AUDIO_LANGUAGES,
  type CatalogAudioLanguageDraft,
} from "@/lib/utils/catalog-audio-languages";
import { UnderlineFilterButton } from "@/components/common/underline-filter-button";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Input,
  integerInputProps,
  sanitizeDigits,
} from "@/components/ui/input";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  ITEM_MENU_HOLD_CLASS,
  useItemMenu,
  useItemMenuGesture,
  type ItemMenuAsk,
  type ItemMenuEntry,
} from "@/components/ui/item-menu";
import {
  MixedRequestQueue,
  type MediaIssueMenu,
  type RegisterMediaIssueMenu,
} from "@/components/views/media-issue-review";
import {
  RequestQueueCard,
  RequestQueueFact,
  RequestQueueFacts,
  RequestQueueStatus,
} from "@/components/views/request-queue-card";
import { formatAudioLanguageLabels } from "@/lib/constants/audio-languages";
import { useRequester } from "@/lib/context/requester-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  liveRequestState,
  OWN_TITLE_STATE_LABEL_KEY,
} from "@/lib/utils/own-request-state";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  facetPassesToggles,
  requestCountByFacet,
  requestCountByStatus,
  requestsWithStatus,
  type RequestQueueType,
  type RequesterFilterOption,
} from "@/lib/utils/media-request-filters";
import { mediaRequestRowActions } from "@/lib/utils/media-request-actions";
import { discoveryTargetKeys } from "@/lib/utils/discovery-target-keys";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { RequestLeaseFields } from "@/components/common/request-lease-fields";
import {
  requestEditChanges,
  type RequestEditChanges,
} from "@/lib/utils/request-edit";
import { useOpenDiscoveryTitle } from "@/lib/hooks/use-open-discovery-title";
import type { LibraryRecord, MediaRequestRecord } from "@/lib/types";
import type {
  RequestRuleDecisionRecord,
  TitleClaimRecord,
} from "@/lib/types/request-rule-sets";
import type { MonitorSelectionDraft } from "@/lib/types/titles";
import {
  REQUEST_LEASE_DAYS_MAX,
  REQUEST_LEASE_DAYS_MIN,
  REQUEST_LEASE_DAY_CHOICES,
  approvalDisabledQualityProfileKeys,
  type ApprovalProfileChoice,
  clampRequestLeaseDays,
  FOREVER_REQUEST_LEASE,
  requestLeaseDraftFromDays,
  type RequestLeaseDraft,
  loadedApprovalProfileChoice,
  updatedApprovalProfileChoice,
  requestApprovalPrefill,
  type RequestApprovalPrefill,
  requestDecisionOutcomeBadgeTone,
  requestDecisionOutcomeText,
  requestFallbackText,
  requestHoldReasonText,
  requestReasonsText,
  requestLeaseBadge,
  requestLeaseBadgeTone,
  requestVoteBadgeTone,
  requestVoteLabelKey,
  titleClaimStateBadgeTone,
  titleClaimStateLabelKey,
} from "@/lib/utils/request-rule-sets";
import {
  EMPTY_MONITOR_SELECTION,
  isMonitorSelectionEmpty,
  monitorSelectionFromRecord,
  monitorSelectionInput,
  monitorSelectionSummaryParts,
} from "@/lib/utils/monitor-selection";
import { useTitleTagDefinitions } from "@/lib/hooks/use-title-tag-definitions";
import type { UiDateTimeFormat } from "@/lib/types/settings";
import { formatUiDateTime } from "@/lib/utils/date-format";
import {
  APPROVE_MEDIA_REQUEST_LEASE_DAYS_ID,
  APPROVE_MEDIA_REQUEST_LEASE_ID,
  APPROVE_MEDIA_REQUEST_AUDIO_PREFIX,
  APPROVE_MEDIA_REQUEST_TAGS_PREFIX,
  TITLE_CLAIM_EXTEND_DATE_ID,
  TITLE_CLAIM_RELEASE_REASON_ID,
  approveMediaRequestLeaseOptionId,
  approveMediaRequestSuggestedId,
  mediaRequestApproveId,
  mediaRequestCancelId,
  mediaRequestClaimsPanelId,
  mediaRequestClaimsToggleId,
  mediaRequestDecisionId,
  mediaRequestDecisionPopoverId,
  mediaRequestDenyReasonId,
  mediaRequestDismissId,
  mediaRequestEditId,
  mediaRequestLeaseId,
  mediaRequestAudioLanguagesId,
  mediaRequestMonitorOptionId,
  mediaRequestMonitorSelectionId,
  mediaRequestPolicyTagsId,
  mediaRequestProfileOptionId,
  mediaRequestReopenId,
  mediaRequestRowId,
  mediaRequestStatusId,
  titleClaimExtendId,
  titleClaimPermanentId,
  titleClaimReleaseId,
  titleClaimRowId,
} from "@/lib/utils/dom-ids";
import { normalizeTitleExternalRating } from "@/lib/utils/title-ratings";
import { LoadingMark } from "@/components/common/loading-mark";
import { HelpLabel, InfoHelp } from "@/components/common/info-help";
import { useFacets } from "@/lib/facets/use-facets";
import { PAGE_GUTTER_CLASS } from "@/lib/utils/panel-styles";

type QualityProfileOption = {
  id: string;
  name: string;
};

type RequestsMode = "admin" | "mine";

const REQUEST_SELECTOR = "[data-media-request-id]";
const REPORT_SELECTOR = "[data-media-issue-id]";
const REQUEST_MENU_ITEMS = { items: `${REQUEST_SELECTOR}, ${REPORT_SELECTOR}` };

/// Radix selects cannot hold an empty value, so "every requester" needs a
/// sentinel that no user id can take.
const ALL_REQUESTERS_VALUE = "__all_requesters__";
type RequestStatusFilter = "all" | MediaRequestRecord["status"];
const queueTypes = [
  { value: "all", label: "requests.type.all" },
  { value: "title", label: "requests.type.title" },
  { value: "report", label: "requests.type.reports" },
] as const;
type RequestFacetFilter = MediaRequestRecord["facet"];

type RequestMonitorType =
  | "MONITORED"
  | "UNMONITORED"
  | "FUTURE_EPISODES"
  | "MISSING_AND_FUTURE_EPISODES"
  | "ALL_EPISODES"
  | "FIRST_SEASON"
  | "PILOT"
  | "ALL_SEASON_PILOTS"
  | "NONE"
  | "ADVANCED";

type UpdateRequestValues = {
  requestedQualityProfileId: string;
  requestedMonitorType?: RequestMonitorType;
  requestedMonitorSelection?: MonitorSelectionDraft;
} & RequestEditChanges;

type ApproveRequestValues = {
  qualityProfileId: string;
  monitorType?: RequestMonitorType;
  monitorSelection?: MonitorSelectionDraft;
  /// The lease the approver granted. `leaseDays` and `leaseForever` are
  /// mutually exclusive — the API refuses both — and sending neither keeps
  /// whatever the requester asked for.
  leaseDays?: number;
  leaseForever?: boolean;
  /// Tags to stamp on the created title. Prefilled from what the policy
  /// emitted, and editable, because the approver is the one who decides what
  /// the title ends up carrying.
  tags?: string[];
  /// The approver's audio languages. A field left out grants what the
  /// requester asked; `null` inherits the library's.
  audioLanguages?: {
    requiredAudioLanguages?: string[] | null;
    preferredAudioLanguages?: string[] | null;
  };
  /// Keys of the library's added quality profiles the created title starts
  /// with switched off. Left out, the request's rules decide.
  disabledQualityProfileKeys?: string[];
};

/// What the approver does with the lease the requester asked for.
type ApprovalLeaseChoice = "requested" | "forever" | "custom" | `${number}`;

/// A claim action waiting on the operator to fill in its one detail.
type PendingClaimAction =
  | { kind: "extend"; claim: TitleClaimRecord; expiresAt: string }
  | { kind: "release"; claim: TitleClaimRecord; reason: string }
  | null;

type RequestsViewProps = {
  mode: RequestsMode;
  canShowAdminMode: boolean;
  canShowRequesterMode: boolean;
  canReviewMediaIssues: boolean;
  reportContextKey: string;
  queueType: RequestQueueType;
  onQueueTypeChange: (type: RequestQueueType) => void;
  onModeChange: (mode: RequestsMode) => void;
  statusFilter: RequestStatusFilter;
  onStatusFilterChange: (status: RequestStatusFilter) => void;
  libraries: LibraryRecord[];
  selectedLibraryIds: string[];
  onSelectedLibraryIdsChange: (libraryIds: string[]) => void;
  /// People on the queue's visible requests; the queue mode alone offers them.
  requesterOptions: RequesterFilterOption[];
  selectedRequesterId: string | null;
  onSelectedRequesterIdChange: (userId: string | null) => void;
  requests: MediaRequestRecord[];
  qualityProfileOptions: QualityProfileOption[];
  loading: boolean;
  /** Why the last load failed; null once one succeeds. */
  loadError: string | null;
  actionRequestId: string | null;
  onRefresh: () => void;
  onLoadQualityProfileOptions: () => void;
  onApprove: (
    request: MediaRequestRecord,
    values: ApproveRequestValues,
  ) => void;
  onDismiss: (request: MediaRequestRecord) => void;
  /// Put a dismissed request back into the pending queue.
  onReopen: (request: MediaRequestRecord) => void;
  onUpdateRequest: (
    request: MediaRequestRecord,
    values: UpdateRequestValues,
  ) => void;
  onCancelRequest: (request: MediaRequestRecord) => void;
  /// Retention claims for the titles requests created, keyed by request id and
  /// loaded only when the operator opens a row's claims panel. A row whose id
  /// is absent has not been asked for yet.
  claimsByRequestId: Record<string, TitleClaimRecord[]>;
  claimsLoadingRequestId: string | null;
  onLoadClaims: (request: MediaRequestRecord) => void;
  onExtendClaim: (claim: TitleClaimRecord, expiresAt: string) => void;
  onConvertClaim: (claim: TitleClaimRecord) => void;
  onReleaseClaim: (claim: TitleClaimRecord, reason: string) => void;
  claimActionId: string | null;
};

function requesterLabel(request: MediaRequestRecord): string {
  return request.requesters
    .map((requester) => requester.username)
    .filter(Boolean)
    .join(", ");
}

function requestExternalIdValue(
  request: MediaRequestRecord,
  source: string,
): string | undefined {
  return request.externalIds.find(
    (externalId) => externalId.source.toLowerCase() === source,
  )?.value;
}

/** The SMG title id a request names, when it holds a positive one. */
function requestSmgId(request: MediaRequestRecord): number | null {
  const value = Number(requestExternalIdValue(request, "smg")?.trim());
  return Number.isInteger(value) && value > 0 ? value : null;
}

function RequesterAvatarStack({ request }: { request: MediaRequestRecord }) {
  const avatarRequesters = request.requesters.filter((requester) =>
    requester.avatarUrl?.trim(),
  );
  if (avatarRequesters.length === 0) {
    return null;
  }
  return (
    <span className="inline-flex -space-x-2 align-middle">
      {avatarRequesters.map((requester) => (
        <span key={requester.userId} title={requester.username}>
          <AuthenticatedAvatar
            avatarUrl={requester.avatarUrl}
            label={requester.username}
            imageClassName="h-6 w-6 rounded-full border border-background bg-muted object-cover ring-1 ring-border"
            fallbackClassName="flex h-6 w-6 items-center justify-center rounded-full border border-background bg-muted text-[10px] text-muted-foreground ring-1 ring-border"
          />
        </span>
      ))}
    </span>
  );
}

function profileLabel(
  profileId: string | null | undefined,
  profileName: string | null | undefined,
  qualityProfileOptions: QualityProfileOption[],
): string | null {
  if (profileName?.trim()) {
    return profileName.trim();
  }
  const normalizedId = profileId?.trim();
  if (!normalizedId) {
    return null;
  }
  return (
    qualityProfileOptions.find((profile) => profile.id === normalizedId)
      ?.name ?? normalizedId
  );
}

function monitorTypeLabel(
  t: ReturnType<typeof useTranslate>,
  value: string | null | undefined,
): string | null {
  const normalized = value?.replace(/[-_\s]/g, "").toLowerCase();
  switch (normalized) {
    case "monitored":
      return t("search.monitorType.monitored");
    case "unmonitored":
      return t("search.monitorType.unmonitored");
    case "futureepisodes":
      return t("search.monitorType.futureEpisodes");
    case "missingandfutureepisodes":
      return t("search.monitorType.missingAndFutureEpisodes");
    case "allepisodes":
      return t("search.monitorType.allEpisodes");
    case "firstseason":
      return t("search.monitorType.firstSeason");
    case "pilot":
      return t("search.monitorType.pilot");
    case "allseasonpilots":
      return t("search.monitorType.allSeasonPilots");
    case "none":
      return t("search.monitorType.none");
    case "advanced":
      return t("search.monitorType.advanced");
    default:
      return value?.trim() || null;
  }
}

function monitorTypeSelectValue(
  facet: MediaRequestRecord["facet"],
  value: string | null | undefined,
): RequestMonitorType {
  const normalized = value?.replace(/[-_\s]/g, "").toLowerCase();
  switch (normalized) {
    case "monitored":
      return "MONITORED";
    case "unmonitored":
      return "UNMONITORED";
    case "missingandfutureepisodes":
      return "MISSING_AND_FUTURE_EPISODES";
    case "allepisodes":
      return "ALL_EPISODES";
    case "firstseason":
      return "FIRST_SEASON";
    case "pilot":
      return "PILOT";
    case "allseasonpilots":
      return "ALL_SEASON_PILOTS";
    case "none":
      return "NONE";
    case "advanced":
      return "ADVANCED";
    case "futureepisodes":
    default:
      return facet === "MOVIE" ? "MONITORED" : "FUTURE_EPISODES";
  }
}

function monitorOptions(
  t: ReturnType<typeof useTranslate>,
): Array<{ value: RequestMonitorType; label: string }> {
  return [
    { value: "FUTURE_EPISODES", label: t("search.monitorType.futureEpisodes") },
    {
      value: "MISSING_AND_FUTURE_EPISODES",
      label: t("search.monitorType.missingAndFutureEpisodes"),
    },
    { value: "ALL_EPISODES", label: t("search.monitorType.allEpisodes") },
    { value: "FIRST_SEASON", label: t("search.monitorType.firstSeason") },
    { value: "PILOT", label: t("search.monitorType.pilot") },
    {
      value: "ALL_SEASON_PILOTS",
      label: t("search.monitorType.allSeasonPilots"),
    },
    { value: "NONE", label: t("search.monitorType.none") },
    { value: "ADVANCED", label: t("search.monitorType.advanced") },
  ];
}

function requestProfileOptionsForLibrary(
  libraries: LibraryRecord[],
  libraryId: string,
  qualityProfileOptions: QualityProfileOption[],
): QualityProfileOption[] {
  const library = libraries.find((library) => library.id === libraryId);
  const requestProfileIds = library?.requestQualityProfileIds?.length
    ? library.requestQualityProfileIds
    : library?.requestQualityProfileDefaultId
      ? [library.requestQualityProfileDefaultId]
      : [];
  return requestProfileIds.map((profileId) => {
    const profile = qualityProfileOptions.find(
      (option) => option.id === profileId,
    );
    return {
      id: profileId,
      name: profile?.name ?? profileId,
    };
  });
}

function statusFilterOptions(
  mode: RequestsMode,
  t: ReturnType<typeof useTranslate>,
  requestOnly: boolean,
): Array<{
  value: RequestStatusFilter;
  label: string;
}> {
  if (mode === "admin") {
    return [
      { value: "PENDING", label: t("requests.status.pending") },
      { value: "APPROVED", label: t("requests.status.approved") },
      { value: "REJECTED", label: t("requests.status.dismissed") },
    ];
  }

  return [
    { value: "all", label: t("label.all") },
    { value: "PENDING", label: t("requests.status.pending") },
    { value: "APPROVED", label: t("requests.status.approved") },
    {
      value: "REJECTED",
      label: t(
        requestOnly
          ? OWN_TITLE_STATE_LABEL_KEY.REJECTED
          : "requests.status.dismissed",
      ),
    },
    { value: "CANCELED", label: t("requests.status.canceled") },
  ];
}

/// How long the media is held for, in one badge. "Requested" is a window nobody
/// has granted yet; "dormant" is a granted one still waiting for the title's
/// first import, so it says "N days from first import" rather than pretending
/// to know when it runs out.
function RequestLeaseBadge({
  request,
  dateTimeFormat,
}: {
  request: MediaRequestRecord;
  dateTimeFormat: UiDateTimeFormat;
}) {
  const t = useTranslate();
  const badge = requestLeaseBadge(request);
  if (!badge) return null;
  const label =
    badge.variant === "forever"
      ? t("requests.leaseForever")
      : badge.variant === "requested"
        ? t("requests.leaseRequested", { count: badge.days })
        : badge.variant === "dormant"
          ? t("requests.leaseDormant", { count: badge.days })
          : badge.variant === "active"
            ? t("requests.leaseActive", {
                date: formatUiDateTime(badge.expiresAt, dateTimeFormat),
              })
            : badge.variant === "expired"
              ? t("requests.leaseExpired")
              : t("requests.leaseReleased");

  return (
    <Badge
      id={mediaRequestLeaseId(request.id)}
      data-request-lease={badge.variant}
      tone={requestLeaseBadgeTone(badge)}
      className="gap-1"
    >
      <Timer className="h-3 w-3" />
      {label}
    </Badge>
  );
}

/// Marks an approve-dialog field whose starting value a rule's shaping
/// suggested. The approver can still change it; the marker only says where
/// the value came from.
function ShapingSuggestedMarker({
  suggested,
  head,
}: {
  suggested: RequestApprovalPrefill["suggested"];
  head: string;
}) {
  const t = useTranslate();
  const ruleSetName = suggested[head];
  if (ruleSetName === undefined) return null;
  return (
    <span
      id={approveMediaRequestSuggestedId(head)}
      data-shaping-suggested={head}
      className="block text-xs text-[var(--scry-info-text)]"
    >
      {t("requests.shapingSuggested", { rule: ruleSetName })}
    </span>
  );
}

/// The decision, and behind a click the whole of what the reader is permitted
/// to see of it.
///
/// `votes` arrives empty for a requester reading their own request — the
/// redaction *is* the empty list, and there is no flag saying which you got —
/// so the popover renders whatever it was handed: votes when there are any,
/// reasons always.
function RequestDecisionChip({
  request,
  decision,
}: {
  request: MediaRequestRecord;
  decision: RequestRuleDecisionRecord;
}) {
  const t = useTranslate();
  const fallbackText = requestFallbackText(decision, t);

  return (
    <Popover>
      <PopoverTrigger asChild>
        <button
          id={mediaRequestDecisionId(request.id)}
          type="button"
          data-request-decision-outcome={decision.effectiveOutcome}
          className="cursor-pointer"
        >
          <Badge
            tone={requestDecisionOutcomeBadgeTone(decision.effectiveOutcome)}
            className="gap-1"
          >
            <ScrollText className="h-3 w-3" />
            {requestDecisionOutcomeText(decision.effectiveOutcome, t)}
          </Badge>
        </button>
      </PopoverTrigger>
      <PopoverContent
        id={mediaRequestDecisionPopoverId(request.id)}
        className="w-[340px] space-y-2 text-xs"
      >
        <p className="text-sm font-semibold">{t("requests.decisionTitle")}</p>
        {decision.policyOutcome !== decision.effectiveOutcome ? (
          <p className="text-muted-foreground">
            {t("requests.decisionPolicySaid", {
              outcome: requestDecisionOutcomeText(decision.policyOutcome, t),
            })}
          </p>
        ) : null}
        {fallbackText ? (
          <p className="text-muted-foreground">{fallbackText}</p>
        ) : null}
        {decision.reasons.length > 0 ? (
          <ul className="list-disc space-y-0.5 pl-4 text-muted-foreground">
            {decision.reasons.map((reason) => {
              const holdText = requestHoldReasonText(reason, t);
              return (
                <li key={`${reason.ruleName}:${reason.code}`}>
                  {holdText ?? <code data-code-font>{reason.code}</code>} —{" "}
                  {reason.ruleName}
                </li>
              );
            })}
          </ul>
        ) : null}
        {decision.votes.length > 0 ? (
          <div className="space-y-1">
            <p className="font-semibold">{t("requests.decisionVotes")}</p>
            <div className="flex flex-wrap gap-1">
              {decision.votes.map((vote) => {
                const labelKey = requestVoteLabelKey(vote.vote);
                return (
                  <Badge
                    key={`${vote.ruleSetId}:${vote.revisionNumber}`}
                    tone={requestVoteBadgeTone(vote.vote)}
                    className="text-[10px]"
                  >
                    <Hint hint={vote.error}>
                      {vote.ruleSetName}: {labelKey ? t(labelKey) : vote.vote}
                    </Hint>
                  </Badge>
                );
              })}
            </div>
          </div>
        ) : null}
        {decision.tags.length > 0 ? (
          <div className="flex flex-wrap gap-1">
            {decision.tags.map((tag) => (
              <Badge key={tag} tone="info" className="text-[10px]">
                {tag}
              </Badge>
            ))}
          </div>
        ) : null}
        {decision.reasons.length === 0 &&
        decision.votes.length === 0 &&
        !decision.fallbackReason ? (
          <p className="text-muted-foreground">
            {t("requests.decisionNothingToShow")}
          </p>
        ) : null}
      </PopoverContent>
    </Popover>
  );
}

/// The holds on a created title, and the three things a manager can do to one.
/// Releasing always asks for a reason: the API refuses a blank one, and the
/// trail is the point of the operation.
function RequestClaimsPanel({
  request,
  claims,
  loading,
  claimActionId,
  dateTimeFormat,
  onConvertClaim,
  onStartExtend,
  onStartRelease,
}: {
  request: MediaRequestRecord;
  claims: TitleClaimRecord[] | undefined;
  loading: boolean;
  claimActionId: string | null;
  dateTimeFormat: UiDateTimeFormat;
  onConvertClaim: (claim: TitleClaimRecord) => void;
  onStartExtend: (claim: TitleClaimRecord) => void;
  onStartRelease: (claim: TitleClaimRecord) => void;
}) {
  const t = useTranslate();
  if (loading && !claims) {
    return (
      <p
        id={mediaRequestClaimsPanelId(request.id)}
        className="text-xs text-[var(--scry-muted3)]"
      >
        {t("label.loading")}
      </p>
    );
  }

  if (!claims || claims.length === 0) {
    return (
      <p
        id={mediaRequestClaimsPanelId(request.id)}
        className="text-xs text-[var(--scry-muted3)]"
      >
        {t("requests.claimsEmpty")}
      </p>
    );
  }

  return (
    <div
      id={mediaRequestClaimsPanelId(request.id)}
      className="space-y-2 rounded-[10px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-3 py-2"
    >
      {claims.map((claim) => {
        const stateKey = titleClaimStateLabelKey(claim.state);
        // Only a live hold can be extended, made permanent or released; a
        // released or converted one is history, and acting on it would write a
        // second claim rather than change the first.
        const live = claim.state === "ACTIVE" || claim.state === "DORMANT";
        const busy = claimActionId === claim.id;
        return (
          <div
            key={claim.id}
            id={titleClaimRowId(claim.id)}
            data-title-claim-state={claim.state}
            data-title-claim-kind={claim.kind}
            className="flex flex-wrap items-center gap-2 text-xs"
          >
            <Badge tone={titleClaimStateBadgeTone(claim.state)}>
              {stateKey ? t(stateKey) : claim.state}
            </Badge>
            <span className="text-[var(--scry-muted3)]">
              {claim.expiresAt
                ? t("requests.claimExpiresAt", {
                    date: formatUiDateTime(claim.expiresAt, dateTimeFormat),
                  })
                : t("requests.claimDurationDays", {
                    count: claim.durationDays ?? 0,
                  })}
            </span>
            {claim.releasedReason ? (
              <span className="text-[var(--scry-muted3)]">
                {t("requests.claimReleasedReason", {
                  reason: claim.releasedReason,
                })}
              </span>
            ) : null}
            {live ? (
              <div className="ml-auto flex flex-wrap gap-1">
                <Button
                  id={titleClaimExtendId(claim.id)}
                  type="button"
                  size="sm"
                  variant="secondary"
                  disabled={busy}
                  onClick={() => onStartExtend(claim)}
                >
                  {t("requests.claimExtend")}
                </Button>
                <Button
                  id={titleClaimPermanentId(claim.id)}
                  type="button"
                  size="sm"
                  variant="secondary"
                  disabled={busy}
                  onClick={() => onConvertClaim(claim)}
                >
                  {t("requests.claimMakePermanent")}
                </Button>
                <Button
                  id={titleClaimReleaseId(claim.id)}
                  type="button"
                  size="sm"
                  variant="secondary"
                  disabled={busy}
                  onClick={() => onStartRelease(claim)}
                >
                  {t("requests.claimRelease")}
                </Button>
              </div>
            ) : null}
          </div>
        );
      })}
    </div>
  );
}

/** What stands in for a requester's list: loading, a failed read, or nothing. */
function RequesterEmptyState({
  loading,
  loadError,
  hasRequests,
  onRetry,
}: {
  loading: boolean;
  loadError: string | null;
  /** The filters hide requests rather than there being none. */
  hasRequests: boolean;
  onRetry: () => void;
}) {
  const t = useTranslate();
  if (loading) {
    return (
      <div
        role="status"
        aria-label={t("label.loading")}
        className="flex justify-center py-10"
      >
        <LoadingMark className="h-6 w-6 text-[var(--scry-accent)]" />
      </div>
    );
  }
  return (
    <div
      id="requests-empty-mine"
      role={loadError ? "alert" : undefined}
      className="flex flex-col items-center gap-4 rounded-[14px] border border-dashed border-[var(--scry-border2)] bg-[var(--scry-surf)] px-4 py-8 text-center text-sm text-[var(--scry-muted3)]"
    >
      <p>
        {loadError ??
          t(hasRequests ? "requests.emptyMine" : "requests.requesterEmpty")}
      </p>
      {loadError ? (
        <Button type="button" variant="outline" onClick={onRetry}>
          {t("label.retry")}
        </Button>
      ) : hasRequests ? null : (
        <Button asChild variant="outline">
          <Link to="/discovery">{t("nav.group.discover")}</Link>
        </Button>
      )}
    </div>
  );
}

export function RequestsView({
  mode,
  canShowAdminMode,
  canShowRequesterMode,
  canReviewMediaIssues,
  reportContextKey,
  queueType,
  onQueueTypeChange,
  onModeChange,
  statusFilter,
  onStatusFilterChange,
  libraries,
  selectedLibraryIds,
  onSelectedLibraryIdsChange,
  requesterOptions,
  selectedRequesterId,
  onSelectedRequesterIdChange,
  requests,
  qualityProfileOptions,
  loading,
  loadError,
  actionRequestId,
  onRefresh,
  onLoadQualityProfileOptions,
  onApprove,
  onDismiss,
  onReopen,
  onUpdateRequest,
  onCancelRequest,
  claimsByRequestId,
  claimsLoadingRequestId,
  onLoadClaims,
  onExtendClaim,
  onConvertClaim,
  onReleaseClaim,
  claimActionId,
}: RequestsViewProps) {
  const t = useTranslate();
  const { requestOnly } = useRequester();
  const { isVisible: isFacetVisible } = useFacets();
  const dateTimeFormat = useUiDateTimeFormat();
  const showModeSwitch = canShowAdminMode && canShowRequesterMode;
  const showLibraryChoice = !requestOnly || libraries.length > 1;
  const HeadingIcon = mode === "admin" ? Inbox : Clock;
  const headingTitle = t(
    mode === "admin" ? "requests.queueTitle" : "requests.myTitle",
  );
  const headingCopy = mode === "admin" ? null : t("requests.myCopy");
  const filters = statusFilterOptions(mode, t, requestOnly);
  const showReports = canReviewMediaIssues && queueType !== "title";
  // Bumped by Refresh so the report queue loads afresh with the requests.
  const [reportsReloadCount, setReportsReloadCount] = React.useState(0);
  const showTitleRequests = !canReviewMediaIssues || queueType !== "report";
  const [adminFacetFilters, setAdminFacetFilters] = React.useState<
    Record<RequestFacetFilter, boolean>
  >({ MOVIE: true, SERIES: true, ANIME: true });
  const statusRequests = React.useMemo(
    () => requestsWithStatus(requests, statusFilter),
    [requests, statusFilter],
  );
  const displayedRequests = React.useMemo(
    () =>
      !showTitleRequests
        ? []
        : mode === "admin"
          ? statusRequests.filter((request) =>
              facetPassesToggles(adminFacetFilters, request.facet),
            )
          : statusRequests,
    [adminFacetFilters, mode, showTitleRequests, statusRequests],
  );
  const selectedLibraries = new Set(selectedLibraryIds);
  const facetsWithRequests = new Set(
    showTitleRequests ? statusRequests.map(({ facet }) => facet) : [],
  );
  const canFilterFacet = (facet: RequestFacetFilter) =>
    isFacetVisible(facet) || facetsWithRequests.has(facet);
  // A hidden facet keeps its toggle only while requests for it exist: those
  // are records to act on, not a choice.
  const facetToggles = (
    [
      ["MOVIE", t("label.movie")],
      ["SERIES", t("search.facetSeries")],
      ["ANIME", t("search.facetAnime")],
    ] as Array<[RequestFacetFilter, string]>
  ).filter(([facet]) => canFilterFacet(facet));
  const reportLibraries = libraries.filter(
    (library) =>
      (selectedLibraries.size === 0 || selectedLibraries.has(library.id)) &&
      (!canFilterFacet(library.facet) ||
        facetPassesToggles(adminFacetFilters, library.facet)),
  );
  const [approvalRequest, setApprovalRequest] =
    React.useState<MediaRequestRecord | null>(null);
  const [approvalProfileId, setApprovalProfileId] = React.useState("");
  const [approvalMonitorType, setApprovalMonitorType] =
    React.useState<RequestMonitorType>("FUTURE_EPISODES");
  const [approvalMonitorSelection, setApprovalMonitorSelection] =
    React.useState<MonitorSelectionDraft>(EMPTY_MONITOR_SELECTION);
  const [approvalSelectionLoading, setApprovalSelectionLoading] =
    React.useState(false);
  const [approvalLeaseChoice, setApprovalLeaseChoice] =
    React.useState<ApprovalLeaseChoice>("requested");
  const [approvalCustomLeaseDays, setApprovalCustomLeaseDays] =
    React.useState(30);
  const [approvalTags, setApprovalTags] = React.useState<string[]>([]);
  const [approvalAudioLanguages, setApprovalAudioLanguages] =
    React.useState<CatalogAudioLanguageDraft>(INHERIT_CATALOG_AUDIO_LANGUAGES);
  const [approvalSuggested, setApprovalSuggested] = React.useState<
    RequestApprovalPrefill["suggested"]
  >({});
  /// Keys of the library's added quality profiles switched off for the
  /// created title. Set only once the switches load for the open request, so
  /// a re-render cannot clear them and nothing is sent before they load.
  const [approvalProfileChoice, setApprovalProfileChoice] =
    React.useState<ApprovalProfileChoice | null>(null);
  const [openClaimsRequestId, setOpenClaimsRequestId] = React.useState<
    string | null
  >(null);
  const [pendingClaimAction, setPendingClaimAction] =
    React.useState<PendingClaimAction>(null);
  const [editRequest, setEditRequest] =
    React.useState<MediaRequestRecord | null>(null);
  const [editProfileId, setEditProfileId] = React.useState("");
  const [editMonitorType, setEditMonitorType] =
    React.useState<RequestMonitorType>("FUTURE_EPISODES");
  const [editMonitorSelection, setEditMonitorSelection] =
    React.useState<MonitorSelectionDraft>(EMPTY_MONITOR_SELECTION);
  const [editSelectionLoading, setEditSelectionLoading] = React.useState(false);
  const [editLease, setEditLease] = React.useState<RequestLeaseDraft>(
    FOREVER_REQUEST_LEASE,
  );
  const [editAudioLanguages, setEditAudioLanguages] =
    React.useState<CatalogAudioLanguageDraft>(INHERIT_CATALOG_AUDIO_LANGUAGES);
  const [cancelConfirmRequest, setCancelConfirmRequest] =
    React.useState<MediaRequestRecord | null>(null);
  const editProfileOptions = React.useMemo(
    () =>
      editRequest
        ? requestProfileOptionsForLibrary(
            libraries,
            editRequest.libraryId,
            qualityProfileOptions,
          )
        : [],
    [editRequest, libraries, qualityProfileOptions],
  );

  React.useEffect(() => {
    if (!approvalRequest) return;
    const requestedProfileId =
      approvalRequest.requestedQualityProfileId?.trim() ?? "";
    const requestedStillValid = qualityProfileOptions.some(
      (profile) => profile.id === requestedProfileId,
    );
    const library = libraries.find(
      (library) => library.id === approvalRequest.libraryId,
    );
    const libraryDefaultProfileId =
      library?.qualityProfileId?.trim() ??
      library?.requestQualityProfileDefaultId?.trim() ??
      "";
    const libraryDefaultStillValid = qualityProfileOptions.some(
      (profile) => profile.id === libraryDefaultProfileId,
    );
    setApprovalProfileId(
      requestedStillValid
        ? requestedProfileId
        : libraryDefaultStillValid
          ? libraryDefaultProfileId
          : (qualityProfileOptions[0]?.id ?? ""),
    );
    setApprovalMonitorType(
      monitorTypeSelectValue(
        approvalRequest.facet,
        approvalRequest.requestedMonitorType,
      ),
    );
    setApprovalMonitorSelection(
      monitorSelectionFromRecord(approvalRequest.requestedMonitorSelection) ??
        EMPTY_MONITOR_SELECTION,
    );
    setApprovalSelectionLoading(false);
    /// "Keep what they asked for" is the default: an approver who has not
    /// touched the lease has not overridden it, and sending neither field is
    /// how the API reads that.
    setApprovalLeaseChoice("requested");
    setApprovalCustomLeaseDays(approvalRequest.requestedLeaseDays ?? 30);
    /// Prefilled from what the policy emitted and the labels a list request's
    /// list applies, and editable: the approver is
    /// the one who decides what the created title actually carries.
    setApprovalTags([...(approvalRequest.policyTags ?? [])]);
    /// Starts at what the requester asked for; left alone, it grants that.
    setApprovalAudioLanguages(
      catalogAudioLanguageDraftFrom(
        approvalRequest.requestedRequiredAudioLanguages,
        approvalRequest.requestedPreferredAudioLanguages,
      ),
    );
    /// A request held for review starts from what its rules' shaping
    /// suggested, over what the requester asked for. Each prefilled field is
    /// marked with the rule set that suggested it.
    const prefill = requestApprovalPrefill(
      approvalRequest.decision,
      approvalRequest.facet,
      qualityProfileOptions,
    );
    if (prefill.qualityProfileId)
      setApprovalProfileId(prefill.qualityProfileId);
    if (prefill.monitorType && approvalRequest.facet !== "MOVIE") {
      setApprovalMonitorType(prefill.monitorType as RequestMonitorType);
      setApprovalMonitorSelection(EMPTY_MONITOR_SELECTION);
    }
    if (prefill.monitorSeasons) {
      setApprovalMonitorType("ADVANCED");
      setApprovalMonitorSelection({
        seasonNumbers: prefill.monitorSeasons,
        seriesMovies: [],
      });
    }
    if (prefill.lease) {
      if (prefill.lease.forever) setApprovalLeaseChoice("forever");
      else if (
        (REQUEST_LEASE_DAY_CHOICES as readonly number[]).includes(
          prefill.lease.days,
        )
      )
        setApprovalLeaseChoice(`${prefill.lease.days}`);
      else {
        setApprovalLeaseChoice("custom");
        setApprovalCustomLeaseDays(prefill.lease.days);
      }
    }
    if (prefill.requiredAudioLanguages || prefill.preferredAudioLanguages) {
      setApprovalAudioLanguages((current) =>
        catalogAudioLanguageDraftFrom(
          prefill.requiredAudioLanguages ??
            (current.requiredMode === "inherit"
              ? null
              : current.requiredMode === "none"
                ? []
                : current.required),
          prefill.preferredAudioLanguages ??
            (current.preferredMode === "inherit" ? null : current.preferred),
        ),
      );
    }
    setApprovalSuggested(prefill.suggested);
  }, [approvalRequest, libraries, qualityProfileOptions]);

  React.useEffect(() => {
    if (!editRequest) return;
    const requestedProfileId =
      editRequest.requestedQualityProfileId?.trim() ?? "";
    const requestedStillAllowed = editProfileOptions.some(
      (profile) => profile.id === requestedProfileId,
    );
    setEditProfileId(
      requestedStillAllowed
        ? requestedProfileId
        : (editProfileOptions[0]?.id ?? ""),
    );
    setEditMonitorType(
      monitorTypeSelectValue(
        editRequest.facet,
        editRequest.requestedMonitorType,
      ),
    );
    setEditMonitorSelection(
      monitorSelectionFromRecord(editRequest.requestedMonitorSelection) ??
        EMPTY_MONITOR_SELECTION,
    );
    setEditSelectionLoading(false);
  }, [editProfileOptions, editRequest]);

  // The picker is mounted (and its metadata query issued) only while this
  // dialog's own monitor-type select says ADVANCED. Reading a request's stored
  // selection for the card summary never fetches anything.
  const approvalAdvancedSelected =
    approvalRequest !== null &&
    approvalRequest.facet !== "MOVIE" &&
    approvalMonitorType === "ADVANCED";
  const approvalTvdbId = approvalRequest
    ? (requestExternalIdValue(approvalRequest, "tvdb")?.trim() ?? "")
    : "";
  const approvalSmgId = approvalRequest ? requestSmgId(approvalRequest) : null;
  // The tag vocabulary is only needed while the approve dialog is open, and
  // this view is mounted for every visit to the requests page.
  const {
    definitions: titleTagDefinitions,
    loading: titleTagDefinitionsLoading,
  } = useTitleTagDefinitions({ enabled: approvalRequest !== null });
  const approvalBlocksConfirm =
    approvalAdvancedSelected &&
    ((!approvalTvdbId && !approvalSmgId) ||
      approvalSelectionLoading ||
      isMonitorSelectionEmpty(approvalMonitorSelection));
  const editAdvancedSelected =
    editRequest !== null &&
    editRequest.facet !== "MOVIE" &&
    editMonitorType === "ADVANCED";
  const editTvdbId = editRequest
    ? (requestExternalIdValue(editRequest, "tvdb")?.trim() ?? "")
    : "";
  const editSmgId = editRequest ? requestSmgId(editRequest) : null;
  const editBlocksConfirm =
    editAdvancedSelected &&
    ((!editTvdbId && !editSmgId) ||
      editSelectionLoading ||
      isMonitorSelectionEmpty(editMonitorSelection));

  const approvalLibrary = approvalRequest
    ? (libraries.find((library) => library.id === approvalRequest.libraryId) ??
      null)
    : null;

  const editLibrary = editRequest
    ? (libraries.find((library) => library.id === editRequest.libraryId) ??
      null)
    : null;

  const openApprovalDialog = (request: MediaRequestRecord) => {
    onLoadQualityProfileOptions();
    setApprovalRequest(request);
  };

  const closeApprovalDialog = () => {
    setApprovalRequest(null);
    setApprovalProfileId("");
    setApprovalMonitorType("FUTURE_EPISODES");
    setApprovalMonitorSelection(EMPTY_MONITOR_SELECTION);
    setApprovalSelectionLoading(false);
    setApprovalLeaseChoice("requested");
    setApprovalTags([]);
    setApprovalAudioLanguages(INHERIT_CATALOG_AUDIO_LANGUAGES);
    setApprovalProfileChoice(null);
    setApprovalSuggested({});
  };

  const confirmApproval = () => {
    if (!approvalRequest || !approvalProfileId) return;
    /// `leaseDays` and `leaseForever` are mutually exclusive on the wire — the
    /// API refuses both — and "keep what they asked for" sends neither.
    const leaseDays =
      approvalLeaseChoice === "requested" || approvalLeaseChoice === "forever"
        ? undefined
        : approvalLeaseChoice === "custom"
          ? clampRequestLeaseDays(approvalCustomLeaseDays)
          : Number(approvalLeaseChoice);
    onApprove(approvalRequest, {
      qualityProfileId: approvalProfileId,
      monitorType:
        approvalRequest.facet === "MOVIE" ? undefined : approvalMonitorType,
      monitorSelection: approvalAdvancedSelected
        ? monitorSelectionInput(approvalMonitorSelection)
        : undefined,
      leaseDays,
      leaseForever: approvalLeaseChoice === "forever" ? true : undefined,
      tags: approvalTags,
      audioLanguages: approvalAudioLanguageOverrides(
        {
          required: approvalRequest.requestedRequiredAudioLanguages,
          preferred: approvalRequest.requestedPreferredAudioLanguages,
        },
        approvalAudioLanguages,
      ),
      disabledQualityProfileKeys: approvalDisabledQualityProfileKeys(
        approvalProfileChoice,
        approvalRequest.id,
      ),
    });
    closeApprovalDialog();
  };

  const toggleClaimsPanel = (request: MediaRequestRecord) => {
    setOpenClaimsRequestId((current) => {
      if (current === request.id) {
        return null;
      }
      // Claims are read only when a row asks for them: a page of approved
      // requests would otherwise be one query per row for a panel nobody opened.
      onLoadClaims(request);
      return request.id;
    });
  };

  const openEditDialog = (request: MediaRequestRecord) => {
    onLoadQualityProfileOptions();
    setEditRequest(request);
    setEditLease(requestLeaseDraftFromDays(request.requestedLeaseDays));
    setEditAudioLanguages(
      catalogAudioLanguageDraftFrom(
        request.requestedRequiredAudioLanguages,
        request.requestedPreferredAudioLanguages,
      ),
    );
  };

  const closeEditDialog = () => {
    setEditRequest(null);
    setEditProfileId("");
    setEditMonitorType("FUTURE_EPISODES");
    setEditMonitorSelection(EMPTY_MONITOR_SELECTION);
    setEditSelectionLoading(false);
  };

  const confirmUpdate = () => {
    if (!editRequest || !editProfileId) return;
    onUpdateRequest(editRequest, {
      requestedQualityProfileId: editProfileId,
      requestedMonitorType:
        editRequest.facet === "MOVIE" ? undefined : editMonitorType,
      requestedMonitorSelection: editAdvancedSelected
        ? monitorSelectionInput(editMonitorSelection)
        : undefined,
      ...requestEditChanges(editRequest, editLease, editAudioLanguages),
    });
    closeEditDialog();
  };

  // Claim actions belong to whoever manages the library; admin mode only ever
  // lists requests in libraries the reader manages, so the mode is the check.
  const canManageRequestClaims = (request: MediaRequestRecord) =>
    mode === "admin" &&
    request.status === "APPROVED" &&
    Boolean(request.createdTitleId);

  const openDiscoveryTitle = useOpenDiscoveryTitle();
  // The keys that may open a request's title in discovery. None once the
  // title is in the library, or while its facet is hidden.
  const requestTargetKeys = (request: MediaRequestRecord): string[] =>
    request.createdTitleId || !isFacetVisible(request.facet)
      ? []
      : discoveryTargetKeys(request.facet, request.externalIds);

  const openRequestTitle = (
    request: MediaRequestRecord,
    targetKeys: string[],
  ) =>
    openDiscoveryTitle(
      request.facet,
      targetKeys,
      undefined,
      liveRequestState(request),
    );

  const requestMenuEntries = (request: MediaRequestRecord): ItemMenuEntry[] => {
    const disabled = actionRequestId !== null;
    const rowActions = mediaRequestRowActions(mode, request.status);
    const entries: ItemMenuEntry[] = [];
    const targetKeys = requestTargetKeys(request);
    if (targetKeys.length > 0) {
      entries.push({
        kind: "action",
        id: "open",
        label: t("title.menuOpen"),
        icon: PanelRightOpen,
        onSelect: () => void openRequestTitle(request, targetKeys),
      });
    }
    if (rowActions.resolve) {
      entries.push(
        {
          kind: "action",
          id: "approve",
          label: t("requests.approve"),
          icon: Check,
          disabled,
          onSelect: () => openApprovalDialog(request),
        },
        {
          kind: "action",
          id: "dismiss",
          label: t("requests.dismiss"),
          icon: X,
          disabled,
          onSelect: () => onDismiss(request),
        },
      );
    }
    if (rowActions.reopen) {
      entries.push({
        kind: "action",
        id: "reopen",
        label: t("requests.reopen"),
        icon: Undo2,
        disabled,
        onSelect: () => onReopen(request),
      });
    }
    if (rowActions.editOwn) {
      entries.push(
        {
          kind: "action",
          id: "modify",
          label: t("requests.modify"),
          icon: Edit,
          disabled,
          onSelect: () => openEditDialog(request),
        },
        {
          kind: "action",
          id: "cancel-request",
          label: t("requests.cancelRequest"),
          icon: XCircle,
          disabled,
          onSelect: () => setCancelConfirmRequest(request),
        },
      );
    }
    if (canManageRequestClaims(request)) {
      entries.push({
        kind: "action",
        id: "claims",
        label: t(
          openClaimsRequestId === request.id
            ? "requests.claimsHide"
            : "requests.claimsShow",
        ),
        icon: Timer,
        onSelect: () => toggleClaimsPanel(request),
      });
    }
    return entries;
  };

  const itemMenu = useItemMenu();
  const requestsById = React.useMemo(
    () => new Map(displayedRequests.map((request) => [request.id, request])),
    [displayedRequests],
  );
  const issueMenus = React.useRef(new Map<string, MediaIssueMenu>());
  const registerIssueMenu = React.useCallback<RegisterMediaIssueMenu>(
    (issueId, menu) => {
      const menus = issueMenus.current;
      menus.set(issueId, menu);
      return () => {
        menus.delete(issueId);
      };
    },
    [],
  );
  const menuGesture = useItemMenuGesture((ask: ItemMenuAsk) => {
    const requestCard = ask.target.closest<HTMLElement>(REQUEST_SELECTOR);
    const reportCard = ask.target.closest<HTMLElement>(REPORT_SELECTOR);
    const request = requestsById.get(requestCard?.dataset.mediaRequestId ?? "");
    const menu = request
      ? { name: request.title, entries: requestMenuEntries(request) }
      : issueMenus.current.get(reportCard?.dataset.mediaIssueId ?? "");
    if (!menu) return;
    itemMenu.open({
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      heading: menu.name,
      label: t("title.menuActionsFor", { name: menu.name }),
      entries: menu.entries,
      opener: (requestCard ?? reportCard)?.querySelector<HTMLElement>(
        "[data-request-actions] button",
      ),
    });
  }, REQUEST_MENU_ITEMS);

  const renderRequestCard = (request: MediaRequestRecord) => {
    // A request with no actions of its own keeps the browser's menu.
    const hasMenu = requestMenuEntries(request).length > 0;
    const targetKeys = requestTargetKeys(request);
    const requesters = requesterLabel(request);
    const imdbId = requestExternalIdValue(request, "imdb");
    const tvdbId = requestExternalIdValue(request, "tvdb");
    const tmdbId = requestExternalIdValue(request, "tmdb");
    const malId = requestExternalIdValue(request, "mal");
    const anilistId = requestExternalIdValue(request, "anilist");
    const anidbId = requestExternalIdValue(request, "anidb");
    const externalRatings = request.externalRatings.map(
      normalizeTitleExternalRating,
    );
    const hasExternalLink =
      Boolean(imdbId) ||
      Boolean(tvdbId) ||
      Boolean(tmdbId) ||
      Boolean(malId) ||
      Boolean(anilistId) ||
      Boolean(anidbId);
    const isResolving = actionRequestId === request.id;
    // Only an in-flight action locks the buttons. Background refreshes (focus
    // and poll pulses) must not, or a click that lands while one is running
    // hits a disabled button and is silently dropped.
    const actionsDisabled = actionRequestId !== null;
    const approveDisabled = actionRequestId !== null;
    const rowActions = mediaRequestRowActions(mode, request.status);
    const canResolveRequest = rowActions.resolve;
    const canEditOwnRequest = rowActions.editOwn;
    const canReopenRequest = rowActions.reopen;
    const decision = request.decision ?? null;
    const policyTags = request.policyTags ?? [];
    const canManageClaims = canManageRequestClaims(request);
    const claimsOpen = openClaimsRequestId === request.id;
    // A denial's "why" is the decision's reasons; there is no separate field,
    // and a requester is permitted exactly this much of it.
    const denyReasons =
      mode === "mine" &&
      request.status === "REJECTED" &&
      decision?.effectiveOutcome === "DENY"
        ? decision.reasons
        : [];
    const libraryLabel =
      libraries.find((library) => library.id === request.libraryId)?.name ??
      request.libraryId;
    // A requester is shown only what they had a choice in.
    const showProfileChoice =
      !requestOnly ||
      requestProfileOptionsForLibrary(
        libraries,
        request.libraryId,
        qualityProfileOptions,
      ).length > 1;
    const requestedProfile =
      profileLabel(
        request.requestedQualityProfileId,
        request.requestedQualityProfileName,
        qualityProfileOptions,
      ) ?? t("requests.libraryDefaultProfile");
    const requestedMonitorType = request.requestedMonitorType
      ? monitorTypeLabel(t, request.requestedMonitorType)
      : null;
    // Null inherits and shows nothing; an empty required list requires none.
    const originalAudioLabel = t("title.originalAudioLanguagePerTitle");
    const requestedRequiredAudio =
      request.requestedRequiredAudioLanguages == null
        ? null
        : formatAudioLanguageLabels(
            request.requestedRequiredAudioLanguages,
            originalAudioLabel,
          ) || t("label.none");
    const requestedPreferredAudio = request.requestedPreferredAudioLanguages
      ?.length
      ? formatAudioLanguageLabels(
          request.requestedPreferredAudioLanguages,
          originalAudioLabel,
        )
      : null;
    const requestedSelection = monitorSelectionSummaryParts(
      request.requestedMonitorSelection,
      {
        specials: t("monitorSelection.specials"),
        season: (seasonNumber) =>
          t("monitorSelection.season", { number: seasonNumber }),
      },
    );
    const requestedSelectionSummary = [
      requestedSelection.seasons.join(", "),
      requestedSelection.movies.length > 0
        ? t("monitorSelection.summaryMovies", {
            movies: requestedSelection.movies.join(", "),
          })
        : "",
    ]
      .filter(Boolean)
      .join(" · ");

    return (
      <RequestQueueCard
        key={request.id}
        id={mediaRequestRowId(request.id)}
        title={request.title}
        poster={request.posterUrl}
        background={request.backgroundUrl}
        data-media-request-id={hasMenu ? request.id : undefined}
        className={hasMenu ? ITEM_MENU_HOLD_CLASS : undefined}
        data-request-status={request.status}
        data-request-title={request.title}
        data-request-facet={request.facet.toLowerCase()}
        data-request-imdb-id={requestExternalIdValue(request, "imdb")}
        data-request-tvdb-id={requestExternalIdValue(request, "tvdb")}
        data-request-tmdb-id={requestExternalIdValue(request, "tmdb")}
      >
        <div className="flex flex-col gap-3 xl:flex-row xl:items-start xl:justify-between">
          <div className="min-w-0">
            <div className="flex flex-wrap items-center gap-2">
              <h2 className="text-[19px] font-semibold leading-tight text-[var(--scry-ink2)]">
                {request.title}
              </h2>
              <RequestQueueStatus
                id={mediaRequestStatusId(request.id)}
                status={request.status}
                labelKey={
                  requestOnly && request.status === "REJECTED"
                    ? OWN_TITLE_STATE_LABEL_KEY.REJECTED
                    : undefined
                }
              />
              <RequestLeaseBadge
                request={request}
                dateTimeFormat={dateTimeFormat}
              />
              {decision && !requestOnly ? (
                <RequestDecisionChip request={request} decision={decision} />
              ) : null}
            </div>
            {!requestOnly &&
            request.status === "PENDING" &&
            policyTags.length > 0 ? (
              <div
                id={mediaRequestPolicyTagsId(request.id)}
                className="mt-2 flex flex-wrap items-center gap-1"
              >
                <span className="text-[11px] text-[var(--scry-faint)]">
                  {t("requests.policyTagsLabel")}
                </span>
                {policyTags.map((tag) => (
                  <Badge key={tag} tone="info" className="text-[10px]">
                    {tag}
                  </Badge>
                ))}
              </div>
            ) : null}
            {denyReasons.length > 0 ? (
              <p
                id={mediaRequestDenyReasonId(request.id)}
                className="mt-2 text-xs text-[var(--scry-danger-text)]"
              >
                {t("requests.denyReason", {
                  reasons: requestReasonsText(denyReasons, t),
                })}
              </p>
            ) : null}
            <p className="mt-1 text-xs text-[var(--scry-muted3)]">
              {request.year ?? t("label.yearUnknown")}
            </p>
          </div>
          <div
            data-request-actions
            className="flex flex-wrap gap-2 xl:justify-end"
          >
            {targetKeys.length > 0 ? (
              <Button
                type="button"
                size="sm"
                variant="secondary"
                data-request-open-title
                aria-label={`${t("title.menuOpen")}: ${request.title}`}
                onClick={() => void openRequestTitle(request, targetKeys)}
              >
                <PanelRightOpen className="h-4 w-4" />
                {t("title.menuOpen")}
              </Button>
            ) : null}
            {canResolveRequest ? (
              <>
                <Button
                  id={mediaRequestApproveId(request.id)}
                  type="button"
                  size="sm"
                  variant="primary"
                  onClick={() => openApprovalDialog(request)}
                  disabled={approveDisabled}
                >
                  {isResolving ? (
                    <LoadingMark className="h-4 w-4" />
                  ) : (
                    <Check className="h-4 w-4" />
                  )}
                  {t("requests.approve")}
                </Button>
                <Button
                  id={mediaRequestDismissId(request.id)}
                  type="button"
                  size="sm"
                  variant="secondary"
                  onClick={() => onDismiss(request)}
                  disabled={actionsDisabled}
                >
                  <X className="h-4 w-4" />
                  {t("requests.dismiss")}
                </Button>
              </>
            ) : null}
            {canReopenRequest ? (
              <Button
                id={mediaRequestReopenId(request.id)}
                type="button"
                size="sm"
                variant="secondary"
                onClick={() => onReopen(request)}
                disabled={actionsDisabled}
              >
                {isResolving ? (
                  <LoadingMark className="h-4 w-4" />
                ) : (
                  <Undo2 className="h-4 w-4" />
                )}
                {t("requests.reopen")}
              </Button>
            ) : null}
            {canEditOwnRequest ? (
              <>
                <Button
                  id={mediaRequestEditId(request.id)}
                  type="button"
                  size="sm"
                  variant="secondary"
                  onClick={() => openEditDialog(request)}
                  disabled={actionsDisabled}
                >
                  <Edit className="h-4 w-4" />
                  {t("requests.modify")}
                </Button>
                <Button
                  id={mediaRequestCancelId(request.id)}
                  type="button"
                  size="sm"
                  variant="secondary"
                  onClick={() => setCancelConfirmRequest(request)}
                  disabled={actionsDisabled}
                >
                  {isResolving ? (
                    <LoadingMark className="h-4 w-4" />
                  ) : (
                    <XCircle className="h-4 w-4" />
                  )}
                  {t("requests.cancelRequest")}
                </Button>
              </>
            ) : null}
            {canManageClaims ? (
              <Button
                id={mediaRequestClaimsToggleId(request.id)}
                type="button"
                size="sm"
                variant="secondary"
                onClick={() => toggleClaimsPanel(request)}
              >
                <Timer className="h-4 w-4" />
                {claimsOpen
                  ? t("requests.claimsHide")
                  : t("requests.claimsShow")}
              </Button>
            ) : null}
          </div>
        </div>
        {canManageClaims && claimsOpen ? (
          <RequestClaimsPanel
            request={request}
            claims={claimsByRequestId[request.id]}
            loading={claimsLoadingRequestId === request.id}
            claimActionId={claimActionId}
            dateTimeFormat={dateTimeFormat}
            onConvertClaim={onConvertClaim}
            onStartExtend={(claim) =>
              setPendingClaimAction({
                kind: "extend",
                claim,
                expiresAt: "",
              })
            }
            onStartRelease={(claim) =>
              setPendingClaimAction({ kind: "release", claim, reason: "" })
            }
          />
        ) : null}
        <p className="line-clamp-4 max-w-[80ch] text-sm leading-6 text-[var(--scry-muted2)]">
          {request.overview || t("title.descriptionUnavailable")}
        </p>
        <TitleRatingsDisplay
          externalRatings={externalRatings}
          fallbackRating={request.rating ?? null}
          fallbackSources={request.ratingSources}
        />
        {hasExternalLink ? (
          <div className="flex flex-wrap items-center gap-2">
            <ImdbExternalLink imdbId={imdbId} size="compact" />
            {request.facet === "MOVIE" ? (
              <TvdbMovieExternalLink
                tvdbId={tvdbId}
                slug={request.slug}
                size="compact"
              />
            ) : (
              <TvdbSeriesExternalLink
                tvdbId={tvdbId}
                slug={request.slug}
                size="compact"
              />
            )}
            <TmdbExternalLink
              mediaType={request.facet === "MOVIE" ? "movie" : "tv"}
              tmdbId={tmdbId}
              size="compact"
            />
            <MalExternalLink malId={malId} size="compact" />
            <AnilistExternalLink anilistId={anilistId} size="compact" />
            <AnidbExternalLink anidbId={anidbId} size="compact" />
          </div>
        ) : null}
        <RequestQueueFacts>
          {requestOnly ? null : (
            <RequestQueueFact icon={User} label={t("requests.requesters")}>
              <div className="flex items-center gap-1.5">
                <RequesterAvatarStack request={request} />
                <span>{requesters || t("label.unknown")}</span>
              </div>
            </RequestQueueFact>
          )}
          {showLibraryChoice ? (
            <RequestQueueFact icon={BookOpen} label={t("nav.library")}>
              {libraryLabel}
            </RequestQueueFact>
          ) : null}
          {showProfileChoice ? (
            <RequestQueueFact
              icon={SlidersVertical}
              label={t("requests.requestedQualityProfile")}
            >
              {requestedProfile}
            </RequestQueueFact>
          ) : null}
          <RequestQueueFact icon={History} label={t("requests.updated")}>
            {formatUiDateTime(request.updatedAt, dateTimeFormat)}
          </RequestQueueFact>
          {requestedMonitorType &&
          !(requestOnly && request.facet === "MOVIE") ? (
            <div className="rounded-[10px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-3 py-2 col-span-2 xl:col-span-4">
              <div className="mb-1 flex items-center gap-1.5 text-[var(--scry-faint)]">
                <CircleCheck className="h-3.5 w-3.5" />
                {t("requests.requestedMonitorType")}
              </div>
              <div className="text-[var(--scry-ink2)]">
                {requestedMonitorType}
              </div>
              {requestedSelectionSummary ? (
                <div
                  id={mediaRequestMonitorSelectionId(request.id)}
                  className="mt-1 text-[var(--scry-ink2)]"
                >
                  {t("monitorSelection.summaryPrefix", {
                    selection: requestedSelectionSummary,
                  })}
                </div>
              ) : null}
            </div>
          ) : null}
          {requestedRequiredAudio || requestedPreferredAudio ? (
            <div
              id={mediaRequestAudioLanguagesId(request.id)}
              className="rounded-[10px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-3 py-2 col-span-2 xl:col-span-4"
            >
              <div className="mb-1 flex items-center gap-1.5 text-[var(--scry-faint)]">
                <Languages className="h-3.5 w-3.5" />
                {t("requests.requestedAudioLanguages")}
              </div>
              {requestedRequiredAudio ? (
                <div className="text-[var(--scry-ink2)]">
                  {t("requests.requestedRequiredAudio", {
                    languages: requestedRequiredAudio,
                  })}
                </div>
              ) : null}
              {requestedPreferredAudio ? (
                <div className="text-[var(--scry-ink2)]">
                  {t("requests.requestedPreferredAudio", {
                    languages: requestedPreferredAudio,
                  })}
                </div>
              ) : null}
            </div>
          ) : null}
        </RequestQueueFacts>
      </RequestQueueCard>
    );
  };

  return (
    // The gutter is kept whether or not the list overflows, so switching to a
    // tab with fewer requests does not drop the scrollbar and slide the page
    // sideways.
    <section
      id="requests-view"
      className="scry-scroll flex min-h-0 flex-1 overflow-y-auto bg-transparent [scrollbar-gutter:stable]"
    >
      {itemMenu.element}
      <div
        className={`mx-auto flex w-full max-w-[1240px] flex-col gap-4 pb-[calc(env(safe-area-inset-bottom)+5rem)] md:pb-[60px] ${PAGE_GUTTER_CLASS}`}
      >
        <PageHeader
          className="mb-2"
          trail={requestOnly ? [] : [t("nav.group.discover")]}
          icon={HeadingIcon}
          title={headingTitle}
          description={headingCopy ?? undefined}
        />

        {showModeSwitch ? (
          <PageTabStrip ariaLabel={t("nav.requests")}>
            <UnderlineFilterButton
              id="requests-mode-admin"
              role="tab"
              size="lg"
              aria-selected={mode === "admin"}
              selected={mode === "admin"}
              label={t("requests.mode.admin")}
              onClick={() => onModeChange("admin")}
            />
            <UnderlineFilterButton
              id="requests-mode-mine"
              role="tab"
              size="lg"
              aria-selected={mode === "mine"}
              selected={mode === "mine"}
              label={t("requests.mode.mine")}
              onClick={() => onModeChange("mine")}
            />
          </PageTabStrip>
        ) : null}

        <div className="flex flex-wrap items-center gap-2">
          {showLibraryChoice ? (
            <LibraryMultiSelect
              libraries={libraries}
              selectedLibraryIds={selectedLibraryIds}
              onSelectedLibraryIdsChange={onSelectedLibraryIdsChange}
              triggerClassName="h-10 w-full rounded-[11px] sm:w-64"
            />
          ) : null}
          {canReviewMediaIssues ? (
            <Select
              value={queueType}
              onValueChange={(value) => {
                const next = queueTypes.find((type) => type.value === value);
                if (next) onQueueTypeChange(next.value);
              }}
            >
              <SelectTrigger
                id="requests-type-filter"
                aria-label={t("requests.type.label")}
                className="h-10 w-full rounded-[11px] sm:w-48"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {queueTypes.map(({ value, label }) => (
                  <SelectItem key={value} value={value}>
                    {t(label)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          ) : null}
          {mode === "admin" &&
          (requesterOptions.length > 0 || selectedRequesterId !== null) ? (
            <Select
              value={selectedRequesterId ?? ALL_REQUESTERS_VALUE}
              onValueChange={(value) =>
                onSelectedRequesterIdChange(
                  value === ALL_REQUESTERS_VALUE ? null : value,
                )
              }
            >
              <SelectTrigger
                id="requests-requester-filter"
                aria-label={t("requests.requesterFilter.label")}
                className="h-10 min-w-44 rounded-[11px]"
              >
                <User className="h-4 w-4 shrink-0 text-[var(--scry-muted3)]" />
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value={ALL_REQUESTERS_VALUE}>
                  {t("requests.requesterFilter.all")}
                </SelectItem>
                {requesterOptions.map((option) => (
                  <SelectItem key={option.userId} value={option.userId}>
                    {option.username}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          ) : null}
          {mode === "admin" && facetToggles.length > 0 ? (
            <ToggleGroup
              type="multiple"
              variant="outline"
              size="md"
              aria-label={t("requests.facetFilter.label")}
              value={facetToggles
                .filter(([facet]) => adminFacetFilters[facet])
                .map(([facet]) => facet)}
              onValueChange={(values) =>
                setAdminFacetFilters((current) => {
                  const next = { ...current };
                  for (const [facet] of facetToggles) {
                    next[facet] = values.includes(facet);
                  }
                  return next;
                })
              }
            >
              {facetToggles.map(([facet, label]) => (
                <ToggleGroupItem
                  key={facet}
                  value={facet}
                  variant="outline"
                  size="md"
                  className="gap-1.5"
                >
                  <span>{label}</span>
                  {showReports ? null : (
                    <Badge
                      tone="neutral"
                      className="h-4 min-w-5 rounded-full px-1 py-0 text-[10px]"
                    >
                      {requestCountByFacet(statusRequests, facet)}
                    </Badge>
                  )}
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
          ) : null}
          <Button
            type="button"
            variant="outline"
            className="h-10 w-10 rounded-[11px] p-0"
            onClick={() => {
              onRefresh();
              if (showReports) setReportsReloadCount((count) => count + 1);
            }}
            disabled={loading}
            aria-label={t("uiAttr.Refresh_requests")}
          >
            {loading ? (
              <LoadingMark className="h-4 w-4" />
            ) : (
              <RefreshCw className="h-4 w-4" />
            )}
          </Button>
        </div>

        <div className="border-b border-[var(--scry-border3)]">
          <div
            role="group"
            aria-label={t("uiAttr.Request_filters")}
            data-slot="filter-tab-row"
            className="relative top-px flex min-h-10 min-w-0 max-w-full flex-wrap items-center justify-start gap-x-5 gap-y-1 border-0 bg-transparent p-0 shadow-none"
          >
            {filters.map((filter) => (
              <UnderlineFilterButton
                key={filter.value}
                selected={statusFilter === filter.value}
                label={filter.label}
                count={
                  showReports
                    ? undefined
                    : requestCountByStatus(requests, filter.value)
                }
                onClick={() => onStatusFilterChange(filter.value)}
              />
            ))}
          </div>
        </div>

        <div {...menuGesture} className="grid gap-4">
          {showReports ? (
            <MixedRequestQueue
              key={JSON.stringify([
                reportContextKey,
                reportLibraries.map(({ id }) => id),
                statusFilter,
                selectedRequesterId,
                reportsReloadCount,
              ])}
              libraries={reportLibraries}
              status={statusFilter === "all" ? null : statusFilter}
              reporterUserId={selectedRequesterId}
              requests={displayedRequests}
              renderRequest={renderRequestCard}
              registerIssueMenu={registerIssueMenu}
              loading={loading}
              empty={
                <div
                  id="requests-empty-admin"
                  className="rounded-[14px] border border-dashed border-[var(--scry-border2)] bg-[var(--scry-surf)] px-4 py-8 text-center text-sm text-[var(--scry-muted3)]"
                >
                  {t("requests.noMatchingQueueItems")}
                </div>
              }
            />
          ) : requestOnly && displayedRequests.length === 0 ? (
            <RequesterEmptyState
              loading={loading}
              loadError={loadError}
              hasRequests={requests.length > 0 || selectedLibraryIds.length > 0}
              onRetry={onRefresh}
            />
          ) : displayedRequests.length === 0 && !loading ? (
            <div
              id={
                mode === "admin"
                  ? "requests-empty-admin"
                  : "requests-empty-mine"
              }
              className="rounded-[14px] border border-dashed border-[var(--scry-border2)] bg-[var(--scry-surf)] px-4 py-8 text-center text-sm text-[var(--scry-muted3)]"
            >
              {mode === "admin" ? t("requests.empty") : t("requests.emptyMine")}
            </div>
          ) : null}

          {showReports ? null : displayedRequests.map(renderRequestCard)}
        </div>
      </div>
      <Dialog
        open={approvalRequest !== null}
        onOpenChange={(open) => {
          if (!open) closeApprovalDialog();
        }}
      >
        <DialogContent
          id="approve-media-request-dialog"
          className="sm:max-h-[85dvh] sm:max-w-md"
        >
          <DialogHeader>
            <DialogTitle>{t("requests.approveTitle")}</DialogTitle>
          </DialogHeader>
          <label className="space-y-2">
            <span className="block text-sm font-medium text-card-foreground">
              {t("requests.approvedQualityProfile")}
            </span>
            <Select
              value={approvalProfileId}
              onValueChange={setApprovalProfileId}
              disabled={actionRequestId !== null}
            >
              <SelectTrigger id="approve-media-request-quality-profile">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {qualityProfileOptions.map((profile) => (
                  <SelectItem
                    id={mediaRequestProfileOptionId("approve", profile.id)}
                    key={profile.id}
                    value={profile.id}
                  >
                    {profile.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <ShapingSuggestedMarker
              suggested={approvalSuggested}
              head="SET_QUALITY_PROFILE"
            />
          </label>
          {approvalRequest && approvalRequest.facet !== "MOVIE" ? (
            <label className="space-y-2">
              <span className="block text-sm font-medium text-card-foreground">
                {t("requests.approvedMonitorType")}
              </span>
              <Select
                value={approvalMonitorType}
                onValueChange={(value) => {
                  const nextMonitorType = value as RequestMonitorType;
                  setApprovalMonitorType(nextMonitorType);
                  if (nextMonitorType !== "ADVANCED") {
                    setApprovalMonitorSelection(EMPTY_MONITOR_SELECTION);
                  }
                }}
                disabled={actionRequestId !== null}
              >
                <SelectTrigger
                  id="approve-media-request-monitor-type"
                  className="w-full"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {monitorOptions(t).map((option) => (
                    <SelectItem
                      id={mediaRequestMonitorOptionId("approve", option.value)}
                      key={option.value}
                      value={option.value}
                    >
                      {option.label}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              <ShapingSuggestedMarker
                suggested={approvalSuggested}
                head="SET_MONITOR"
              />
            </label>
          ) : null}
          {approvalRequest && approvalAdvancedSelected ? (
            <MonitorSelectionPicker
              facet={approvalRequest.facet}
              smgId={approvalSmgId}
              tvdbId={approvalTvdbId}
              value={approvalMonitorSelection}
              onChange={setApprovalMonitorSelection}
              onLoadingChange={setApprovalSelectionLoading}
              disabled={actionRequestId !== null}
              idPrefix="approve-media-request"
            />
          ) : null}
          {approvalRequest && approvalAdvancedSelected ? (
            <ShapingSuggestedMarker
              suggested={approvalSuggested}
              head="SET_MONITOR_SEASONS"
            />
          ) : null}
          {approvalRequest ? (
            <label className="space-y-2">
              <span className="block text-sm font-medium text-card-foreground">
                {t("requests.approvedLease")}
              </span>
              <Select
                value={approvalLeaseChoice}
                onValueChange={(value) =>
                  setApprovalLeaseChoice(value as ApprovalLeaseChoice)
                }
                disabled={actionRequestId !== null}
              >
                <SelectTrigger id={APPROVE_MEDIA_REQUEST_LEASE_ID}>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem
                    id={approveMediaRequestLeaseOptionId("requested")}
                    value="requested"
                  >
                    {approvalRequest.requestedLeaseDays == null
                      ? t("requests.approvedLeaseKeepForever")
                      : t("requests.approvedLeaseKeepRequested", {
                          count: approvalRequest.requestedLeaseDays,
                        })}
                  </SelectItem>
                  <SelectItem
                    id={approveMediaRequestLeaseOptionId("forever")}
                    value="forever"
                  >
                    {t("search.keepForForever")}
                  </SelectItem>
                  {REQUEST_LEASE_DAY_CHOICES.map((days) => (
                    <SelectItem
                      id={approveMediaRequestLeaseOptionId(String(days))}
                      key={days}
                      value={String(days)}
                    >
                      {t("search.keepForDays", { count: days })}
                    </SelectItem>
                  ))}
                  <SelectItem
                    id={approveMediaRequestLeaseOptionId("custom")}
                    value="custom"
                  >
                    {t("search.keepForCustom")}
                  </SelectItem>
                </SelectContent>
              </Select>
              {approvalLeaseChoice === "custom" ? (
                <Input
                  id={APPROVE_MEDIA_REQUEST_LEASE_DAYS_ID}
                  {...integerInputProps}
                  min={REQUEST_LEASE_DAYS_MIN}
                  max={REQUEST_LEASE_DAYS_MAX}
                  value={approvalCustomLeaseDays}
                  disabled={actionRequestId !== null}
                  onChange={(event) =>
                    setApprovalCustomLeaseDays(
                      Number(sanitizeDigits(event.target.value)) || 0,
                    )
                  }
                  onBlur={() =>
                    setApprovalCustomLeaseDays((days) =>
                      clampRequestLeaseDays(days),
                    )
                  }
                />
              ) : null}
              <ShapingSuggestedMarker
                suggested={approvalSuggested}
                head="SET_LEASE_DAYS"
              />
            </label>
          ) : null}
          {approvalRequest ? (
            <div className="space-y-2">
              <span className="block text-sm font-medium text-card-foreground">
                {t("requests.approvedAudioLanguages")}
              </span>
              <CatalogAudioLanguageFields
                idPrefix={APPROVE_MEDIA_REQUEST_AUDIO_PREFIX}
                value={approvalAudioLanguages}
                onChange={setApprovalAudioLanguages}
                inheritedRequired={
                  approvalLibrary?.inheritedRequiredAudioLanguages ?? null
                }
                inheritedPreferred={
                  approvalLibrary?.inheritedPreferredAudioLanguages ?? null
                }
                disabled={actionRequestId !== null}
              />
              <ShapingSuggestedMarker
                suggested={approvalSuggested}
                head="SET_REQUIRED_AUDIO_LANGUAGES"
              />
              <ShapingSuggestedMarker
                suggested={approvalSuggested}
                head="SET_PREFERRED_AUDIO_LANGUAGES"
              />
            </div>
          ) : null}
          {approvalRequest ? (
            <NewTitleQualityProfilesFields
              key={approvalRequest.id}
              idPrefix="approve-media-request"
              libraryId={approvalRequest.libraryId}
              mainQualityProfileName={
                qualityProfileOptions.find(
                  (profile) => profile.id === approvalProfileId,
                )?.name
              }
              value={
                approvalDisabledQualityProfileKeys(
                  approvalProfileChoice,
                  approvalRequest.id,
                ) ?? []
              }
              onLoaded={(rows) =>
                setApprovalProfileChoice(
                  loadedApprovalProfileChoice(
                    approvalRequest.id,
                    rows,
                    requestApprovalPrefill(
                      approvalRequest.decision,
                      approvalRequest.facet,
                      qualityProfileOptions,
                    ).disabledQualityProfiles,
                  ),
                )
              }
              onChange={(keys) =>
                setApprovalProfileChoice((choice) =>
                  updatedApprovalProfileChoice(
                    choice,
                    approvalRequest.id,
                    keys,
                  ),
                )
              }
              disabled={actionRequestId !== null}
            >
              <ShapingSuggestedMarker
                suggested={approvalSuggested}
                head="DISABLE_QUALITY_PROFILES"
              />
            </NewTitleQualityProfilesFields>
          ) : null}
          {approvalRequest ? (
            <div className="space-y-2">
              <HelpLabel
                className="text-sm font-medium text-card-foreground"
                label={t("requests.approvedTags")}
                help={t("requests.approvedTagsHelp")}
              />
              {/* The registry is the vocabulary: an approver picks from the
                  same list the title editor offers rather than typing a label
                  the server would then refuse after they pressed approve. */}
              <TitleTagsPicker
                value={approvalTags}
                onChange={setApprovalTags}
                definitions={titleTagDefinitions}
                loading={titleTagDefinitionsLoading}
                disabled={actionRequestId !== null}
                idPrefix={APPROVE_MEDIA_REQUEST_TAGS_PREFIX}
                emptyValueText={t("requests.approvedTagsNone")}
              />
            </div>
          ) : null}
          <DialogFooter>
            <Button
              id="approve-media-request-cancel"
              type="button"
              variant="outline"
              onClick={closeApprovalDialog}
            >
              {t("label.cancel")}
            </Button>
            <Button
              id="approve-media-request-confirm"
              type="button"
              onClick={confirmApproval}
              disabled={
                !approvalProfileId ||
                actionRequestId !== null ||
                approvalBlocksConfirm
              }
            >
              <Check className="h-4 w-4" />
              {t("requests.approve")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
      <Dialog
        open={editRequest !== null}
        onOpenChange={(open) => {
          if (!open) closeEditDialog();
        }}
      >
        <DialogContent id="edit-media-request-dialog" className="sm:max-w-sm">
          <DialogHeader>
            <DialogTitle>{t("requests.modifyTitle")}</DialogTitle>
          </DialogHeader>
          {/* A choice of one is not a question worth asking. */}
          {editProfileOptions.length === 1 ? null : (
            <label className="space-y-2">
              <span className="block text-sm font-medium text-card-foreground">
                {t("requests.requestedQualityProfile")}
              </span>
              <Select
                value={editProfileId}
                onValueChange={setEditProfileId}
                disabled={
                  actionRequestId !== null || editProfileOptions.length === 0
                }
              >
                <SelectTrigger id="edit-media-request-quality-profile">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {editProfileOptions.map((profile) => (
                    <SelectItem
                      id={mediaRequestProfileOptionId("edit", profile.id)}
                      key={profile.id}
                      value={profile.id}
                    >
                      {profile.name}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </label>
          )}
          {editRequest && editRequest.facet !== "MOVIE" ? (
            <label className="space-y-2">
              <span className="block text-sm font-medium text-card-foreground">
                {t("requests.requestedMonitorType")}
              </span>
              <Select
                value={editMonitorType}
                onValueChange={(value) => {
                  const nextMonitorType = value as RequestMonitorType;
                  setEditMonitorType(nextMonitorType);
                  if (nextMonitorType !== "ADVANCED") {
                    setEditMonitorSelection(EMPTY_MONITOR_SELECTION);
                  }
                }}
                disabled={actionRequestId !== null}
              >
                <SelectTrigger id="edit-media-request-monitor-type">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {monitorOptions(t).map((option) => (
                    <SelectItem
                      id={mediaRequestMonitorOptionId("edit", option.value)}
                      key={option.value}
                      value={option.value}
                    >
                      {option.label}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </label>
          ) : null}
          {editRequest && editAdvancedSelected ? (
            <MonitorSelectionPicker
              facet={editRequest.facet}
              smgId={editSmgId}
              tvdbId={editTvdbId}
              value={editMonitorSelection}
              onChange={setEditMonitorSelection}
              onLoadingChange={setEditSelectionLoading}
              disabled={actionRequestId !== null}
              idPrefix="edit-media-request"
            />
          ) : null}
          <RequestLeaseFields
            idPrefix="edit-media-request"
            value={editLease}
            onChange={setEditLease}
            disabled={actionRequestId !== null}
          />
          <CatalogAudioLanguageFields
            idPrefix="edit-media-request"
            value={editAudioLanguages}
            onChange={setEditAudioLanguages}
            inheritedRequired={
              editLibrary?.inheritedRequiredAudioLanguages ?? null
            }
            inheritedPreferred={
              editLibrary?.inheritedPreferredAudioLanguages ?? null
            }
            disabled={actionRequestId !== null}
          />
          <DialogFooter>
            <Button
              id="edit-media-request-cancel"
              type="button"
              variant="outline"
              onClick={closeEditDialog}
            >
              {t("label.cancel")}
            </Button>
            <Button
              id="edit-media-request-confirm"
              type="button"
              onClick={confirmUpdate}
              disabled={
                !editProfileId || actionRequestId !== null || editBlocksConfirm
              }
            >
              <Save className="h-4 w-4" />
              {t("requests.saveChanges")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
      <ConfirmDialog
        open={cancelConfirmRequest !== null}
        contentId="cancel-media-request-dialog"
        confirmButtonId="cancel-media-request-confirm"
        cancelButtonId="cancel-media-request-keep"
        title={t("requests.cancelRequest")}
        description={
          cancelConfirmRequest
            ? t("requests.cancelRequestConfirm", {
                name: cancelConfirmRequest.title,
              })
            : ""
        }
        confirmLabel={t("requests.cancelRequest")}
        cancelLabel={t("requests.keepRequest")}
        onConfirm={() => {
          if (cancelConfirmRequest) onCancelRequest(cancelConfirmRequest);
          setCancelConfirmRequest(null);
        }}
        onCancel={() => setCancelConfirmRequest(null)}
      />
      <Dialog
        open={pendingClaimAction !== null}
        onOpenChange={(open) => {
          if (!open) setPendingClaimAction(null);
        }}
      >
        <DialogContent id="title-claim-dialog" className="sm:max-w-sm">
          <DialogHeader>
            <DialogTitle>
              {pendingClaimAction?.kind === "release"
                ? t("requests.claimReleaseTitle")
                : t("requests.claimExtendTitle")}
            </DialogTitle>
          </DialogHeader>
          {pendingClaimAction?.kind === "extend" ? (
            <label className="space-y-2">
              <span className="block text-sm font-medium text-card-foreground">
                {t("requests.claimExtendUntil")}
              </span>
              <Input
                id={TITLE_CLAIM_EXTEND_DATE_ID}
                type="date"
                value={pendingClaimAction.expiresAt}
                onChange={(event) =>
                  setPendingClaimAction((prev) =>
                    prev && prev.kind === "extend"
                      ? { ...prev, expiresAt: event.target.value }
                      : prev,
                  )
                }
              />
            </label>
          ) : null}
          {pendingClaimAction?.kind === "release" ? (
            <div className="space-y-2">
              <span className="flex items-center gap-1 text-sm font-medium text-card-foreground">
                <label htmlFor={TITLE_CLAIM_RELEASE_REASON_ID}>
                  {t("requests.claimReleaseReason")}
                </label>
                <InfoHelp
                  text={t("requests.claimReleaseReasonHelp")}
                  ariaLabel={t("requests.claimReleaseReason")}
                />
              </span>
              <Input
                id={TITLE_CLAIM_RELEASE_REASON_ID}
                value={pendingClaimAction.reason}
                placeholder={t("requests.claimReleaseReasonPlaceholder")}
                onChange={(event) =>
                  setPendingClaimAction((prev) =>
                    prev && prev.kind === "release"
                      ? { ...prev, reason: event.target.value }
                      : prev,
                  )
                }
              />
            </div>
          ) : null}
          <DialogFooter>
            <Button
              id="title-claim-cancel"
              type="button"
              variant="outline"
              onClick={() => setPendingClaimAction(null)}
            >
              {t("label.cancel")}
            </Button>
            <Button
              id="title-claim-confirm"
              type="button"
              disabled={
                claimActionId !== null ||
                pendingClaimAction === null ||
                (pendingClaimAction.kind === "extend"
                  ? !pendingClaimAction.expiresAt
                  : !pendingClaimAction.reason.trim())
              }
              onClick={() => {
                if (!pendingClaimAction) return;
                if (pendingClaimAction.kind === "extend") {
                  // The picker gives a day; the API takes an instant, and the
                  // hold should survive the whole of the day the operator named.
                  onExtendClaim(
                    pendingClaimAction.claim,
                    `${pendingClaimAction.expiresAt}T23:59:59Z`,
                  );
                } else {
                  onReleaseClaim(
                    pendingClaimAction.claim,
                    pendingClaimAction.reason.trim(),
                  );
                }
                setPendingClaimAction(null);
              }}
            >
              <Check className="h-4 w-4" />
              {t("label.yes")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </section>
  );
}
