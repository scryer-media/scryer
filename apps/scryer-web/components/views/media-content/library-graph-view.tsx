import * as React from "react";
import { useLibraryGraphHistory } from "@/lib/hooks/use-library-graph-history";
import { useLibraryGraphLayout } from "@/lib/hooks/use-library-graph-layout";
import Graph from "graphology";
import Sigma, { DEFAULT_STYLES } from "sigma";
import { sdfRectangle } from "sigma/rendering";
import { useClient } from "urql";
import { ArrowUpRight, ArrowLeft } from "lucide-react";

import { Button } from "@/components/ui/button";
import { LibraryGraphSelectionCard } from "./library-graph-selection-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { discoveryNeighborsQuery } from "@/lib/graphql/queries";
import { useAuth } from "@/lib/hooks/use-auth";
import { useTitleMoreLikeThisActions } from "@/lib/hooks/use-title-more-like-this-actions";
import type { DiscoveryItem, DiscoveryNeighbors } from "@/lib/types/discovery";
import { discoveryItemFacet } from "@/lib/utils/discovery-actions";
import { discoveryErrorMessage } from "@/lib/utils/discovery-error-message";
import { discoveryItemDisplayTitle } from "@/lib/utils/discovery-display";
import type { LibraryGraphLayout } from "@/lib/utils/library-graph-arrays";
import { createRectIndex } from "@/lib/utils/library-graph-labels";
import { graphSelectionCatalogTitle } from "@/lib/utils/library-graph-selection";
import {
  LIBRARY_PERMISSIONS,
  hasAnyLibraryPermission,
} from "@/lib/utils/permissions";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";
import {
  GRAPH_POSTER_ASPECT_RATIO,
  GRAPH_POSTER_CORNER_RADIUS_RATIO,
  createGraphPosterSprites,
  drawGraphPoster,
  type GraphPosterSprites,
  graphPosterArtworkOpacity,
  graphPosterUrls,
  graphPosterVariantUrls,
  isOriginalGraphPosterUrl,
  isThumbnailGraphPosterUrl,
  createGraphPosterAdmission,
  prepareGraphPosterImages,
  graphPosterBounds,
  graphPosterHoverable,
  graphRelationOpacity,
  changedGraphViewportEdges,
  traceGraphPoster,
} from "@/lib/utils/library-graph-posters";
import {
  drawGraphRelations,
  hitGraphRelation,
  type GraphRelation,
  type GraphRelationHit,
  type GraphRelationNode,
} from "@/lib/utils/library-graph-relations";
import { createGraphHoverIntent } from "@/lib/utils/library-graph-hover-intent";
import type { Facet, TitleRecord } from "@/lib/types/titles";
import {
  UNPLACED_CLUSTER_ID,
  type LibraryGraphResult,
} from "@/lib/types/library-graph";
import {
  edgePairKey,
  egoGraphState,
  egoRingGroups,
  toggleClusterExpanded,
  type GraphNode,
  type GraphState,
} from "@/lib/utils/library-graph-merge";
import { GraphAdjacency } from "@/lib/utils/library-graph-adjacency";
import {
  createGraphScene,
  projectGraphPoint,
  type GraphProjection,
  type GraphScene,
} from "@/lib/utils/library-graph-scene";
import {
  LIBRARY_GRAPH_COLLAPSE_THRESHOLD,
  displayedLibraryGraph,
  graphDetailClusters,
  graphDetailPosterSize,
  graphDetailOpacity,
  graphNeighborhoodBounds,
  libraryGraphOverviewPreview,
  joinLibraryGraphToTitles,
  sameTitleRecords,
  libraryGraphEdgeKindLabels,
  libraryGraphGroupName,
  libraryGraphNamedClusterIds,
  neighborReason,
  neighborReasonLines,
  RECOMMENDATION_SECTION_LIMIT,
  recommendationSectionName,
  recommendationSections,
  titleIndexByMatchKey,
  titleMatchKeys,
  type NeighborReason,
  type RecommendationSection,
} from "@/lib/utils/library-graph-model";
import {
  egoLayout,
  tweenPositions,
  easeOutCubic,
  type LayoutPoint,
} from "@/lib/utils/library-graph-layout";
import {
  browserCacheStore,
  browserCacheZstdCodec,
} from "@/lib/utils/browser-cache";
import {
  libraryGraphCacheKey,
  readCachedGraphTitles,
  readCachedLibraryGraphWithin,
  writeCachedGraphTitles,
  writeCachedLibraryGraph,
} from "@/lib/utils/library-graph-cache";
import { libraryGraphSourceForCatalog } from "@/lib/utils/library-graph-source";
import {
  beginExpansion,
  collapseTraversalToCrumb,
  emptyTraversal,
  expandTraversal,
  firstNodeInCluster,
  ghostSubjectKey,
  invalidateExpansions,
  isCurrentExpansion,
  isGhostSubjectKey,
  LIBRARY_GRAPH_GHOST_CAP,
  isLibraryItem,
  moreLikeThisEdgeKinds,
  neighborTargetKey,
  nextNodeInCluster,
  ownedNodeIndex,
  ownedSubjectForItem,
  stampGhostTitle,
  traversalGraphState,
  type KeyboardNode,
  type OwnedNodeIndex,
  type TraversalState,
} from "@/lib/utils/library-graph-traversal";

const CLUSTER_COLORS = [
  "#5b64ff",
  "#14b8a6",
  "#f59e0b",
  "#ec4899",
  "#22c55e",
  "#8b5cf6",
  "#06b6d4",
  "#ef4444",
];
const UNPLACED_COLOR = "#7a8499";
/** How long the zoom must rest before posters load a sharper variant. */
const POSTER_UPGRADE_REST_MS = 150;
/** A reload of an already drawn graph that finishes sooner shows nothing. */
const REFRESH_INDICATOR_DELAY_MS = 600;
const NO_NODE_OVERRIDES = Object.freeze({});
const COLLAPSED_NODE = Object.freeze({ color: "rgba(0, 0, 0, 0)" });
const HOVER_NEAR_NODE = Object.freeze({ zIndex: 1 });
const MIN_POSTER_RADIUS_PX = 18;
const HULL_PADDING_PX = 18;
/** Outline padding past a small library's title centres, in layout units. */
const SPACIOUS_HULL_PADDING = 30;
// How far a neighbourhood name may wander from its titles to find a spot
// that covers none of them: rings this far apart, this many rings.
const HULL_LABEL_SEARCH_STEP_PX = 14;
const HULL_LABEL_SEARCH_RINGS = 10;
/** How many neighbours one expansion asks for. */
const NEIGHBOR_LIMIT = 24;
/**
 * Every title is drawn the same size; how well known a title is never sizes
 * its poster.
 */
const TITLE_NODE_SIZE = 12;
/**
 * A poster's half-height in layout units in a library small enough never to
 * fold its neighbourhoods: the posters fill their spiral slots, clear of
 * their neighbours, and scale with the zoom like the layout does.
 */
const SPACIOUS_POSTER_HALF_HEIGHT = 15;

/** How long nodes take to move between the overview and a focused node. */
/**
 * How much a focused view's posters may grow: as far as the closest pair of
 * titles on its rings allows, within `FOCUS_POSTER_MAX_SCALE`, and never
 * below their base size. The centre counts only as far as the inner ring.
 * A focused view holds one title and its neighbours, a few dozen at most,
 * so comparing every pair stays small.
 */
function focusPosterScaleFor(
  targets: ReadonlyMap<string, LayoutPoint>,
  center: string,
  pixelsPerUnit: number,
): number {
  const points = [...targets]
    .filter(([key]) => key !== center)
    .map(([, point]) => point);
  if (points.length === 0) return 1;
  let closest = Infinity;
  for (let i = 0; i < points.length; i += 1) {
    const a = points[i];
    // The centre poster is larger, so its gap is weighed against both radii.
    closest = Math.min(
      closest,
      (Math.hypot(a.x, a.y) * 2 * FOCUS_GHOST_RADIUS_PX) /
        (FOCUS_GHOST_RADIUS_PX + FOCUS_CENTER_RADIUS_PX),
    );
    for (let j = i + 1; j < points.length; j += 1) {
      const b = points[j];
      closest = Math.min(closest, Math.hypot(a.x - b.x, a.y - b.y));
    }
  }
  const roomRadius = (closest * pixelsPerUnit) / FOCUS_POSTER_GAP_RADII;
  return Math.min(
    FOCUS_POSTER_MAX_SCALE,
    Math.max(1, roomRadius / FOCUS_GHOST_RADIUS_PX),
  );
}

/** The last graph each exploration was merged into: the one waiting for its
 * layout and the one drawn are the same but for a moment. */
const exploredGraphs = new WeakMap<
  TraversalState<DiscoveryItem>,
  { base: GraphState; graph: GraphState }
>();

function exploredGraph(
  base: GraphState,
  traversal: TraversalState<DiscoveryItem>,
): GraphState {
  const known = exploredGraphs.get(traversal);
  if (known?.base === base) return known.graph;
  const graph = traversalGraphState(base, traversal);
  exploredGraphs.set(traversal, { base, graph });
  return graph;
}

/** The graph holding only `key`, drawn alone while its neighbours load. */
function soloGraphState(graph: GraphState, key: string): GraphState {
  return {
    nodes: graph.nodes.filter((node) => node.subjectKey === key),
    edges: [],
    clusters: graph.clusters,
  };
}

/**
 * The leaving titles as last drawn, fading over `span` of the glide.
 */
type Afterimage = { canvas: HTMLCanvasElement; alpha: number; span: number };

/**
 * Paints the overlay once without the titles that stay in the next view and
 * returns a copy of it, for the leaving titles to fade out from. Null when
 * there is no overlay to copy.
 */
function captureAfterimage(
  overlay: HTMLCanvasElement | null,
  excludeRef: { current: ReadonlySet<string> | null },
  staying: ReadonlySet<string>,
  draw: () => void,
): Afterimage | null {
  if (!overlay || overlay.width === 0 || overlay.height === 0) return null;
  excludeRef.current = staying;
  try {
    draw();
  } finally {
    excludeRef.current = null;
  }
  const canvas = document.createElement("canvas");
  canvas.width = overlay.width;
  canvas.height = overlay.height;
  const context = canvas.getContext("2d");
  if (!context) return null;
  context.drawImage(overlay, 0, 0);
  return { canvas, alpha: 1, span: 1 };
}

const FOCUS_TWEEN_MS = 450;
// How long past the glide a picked title may wait to open if no glide ends.
const SELECT_AFTER_GLIDE_SLACK_MS = 80;
/** The outer ring of a focused node's neighbours, as a share of the frame. */
const FOCUS_OUTER_RADIUS_SHARE = 0.78;
/** The least on-screen gap between neighbours on one ring. */
const FOCUS_RING_SPACING_PX = 68;
/** Room left beside the outer ring for its labels. */
const FOCUS_LABEL_ROOM_PX = 130;
const FOCUS_MIN_OUTER_RADIUS_PX = 90;
// Focused-view node radii in screen pixels, large enough that every title on
// the rings shows its poster.
const FOCUS_CENTER_RADIUS_PX = 28;
// Recommendations on the outer rings.
const FOCUS_GHOST_RADIUS_PX = 26;
/** A focused neighbour's radius. */
const FOCUS_NEIGHBOR_RADIUS_PX = 20;
/**
 * How far focused-view posters may grow when the rings leave room: a large
 * canvas or a sparse view draws them up to this many times their base size.
 */
const FOCUS_POSTER_MAX_SCALE = 2.4;
/** The canvas side at which the focused centre poster is its base size. */
const FOCUS_BASE_CANVAS_PX = 560;
/** The gap between two posters' centres, in poster radii, they keep. */
const FOCUS_POSTER_GAP_RADII = 2.8;
/** Focused-view labels longer than this are cut short. */
const FOCUS_LABEL_MAX_CHARS = 28;

type NodeAttributes = {
  x: number;
  y: number;
  size: number;
  color: string;
  baseSize: number;
  baseColor: string;
  unselectedSize?: number;
  unselectedColor?: string;
  label: string;
  titleId?: string;
  posterUrl?: string | null;
  collapsedClusterId?: number;
  detailOpacity?: number;
  hull?: readonly LayoutPoint[];
  dots?: readonly LayoutPoint[];
  clusterId: number;
  /** A title reached by exploring, not in the library. */
  ghost?: boolean;
};

// Layout frames only move nodes, so sigma is told only positions changed.
const POSITION_HINTS: { attributes: (keyof NodeAttributes)[] } = {
  attributes: ["x", "y"],
};

type GraphLoadStatus = "pending" | "loaded" | "notBuilt" | "failed";

type ExpandNotice = { key: string; kind: "empty" };

type GraphLink = GraphState["edges"][number];

/** The links of the drawn graph, and how one is painted. A large graph has
 * far more links than any view shows, so each is styled as it comes into
 * view rather than all of them on every fold. */
type LinkStore = {
  links: GraphAdjacency<GraphLink>;
  style: (link: GraphLink) => { size: number; color: string };
};

type LibraryGraphStore = Graph<NodeAttributes>;

type Hover =
  | { kind: "node"; key: string; x: number; y: number; lines: string[] }
  | {
      kind: "edge";
      from: string;
      to: string;
      x: number;
      y: number;
      lines: string[];
    };

/**
 * A named neighbourhood's colour, by its place in `order`. Any other title,
 * in no named neighbourhood, takes the plain unplaced colour.
 */
function clusterColor(clusterId: number, order: readonly number[]): string {
  const position = order.indexOf(clusterId);
  if (position < 0) {
    return UNPLACED_COLOR;
  }
  return CLUSTER_COLORS[position % CLUSTER_COLORS.length];
}

function graphTransitionBlobs(
  groups: readonly { id: number; count: number; name: string; color: string }[],
  layout: LibraryGraphLayout | null,
  expanded: ReadonlySet<number>,
  spacing: number,
  sizeScale: number,
): NodeAttributes[] {
  const opacity = 1 - graphDetailOpacity(spacing);
  if (!layout || opacity === 0) return [];
  return groups.flatMap((group) => {
    const center = layout.positions.get(`cluster:${group.id}`);
    if (!center || !expanded.has(group.id)) return [];
    const baseSize = 24 * Math.sqrt(group.count);
    return [
      {
        ...center,
        label: group.name,
        clusterId: group.id,
        collapsedClusterId: group.id,
        hull: layout.hulls.get(group.id),
        dots: layout.dots.get(group.id),
        baseSize,
        size: (baseSize * spacing) / 34 / sizeScale,
        color: group.color,
        baseColor: group.color,
        detailOpacity: opacity,
      },
    ];
  });
}

// The camera at rest: unzoomed and centred on the layout's origin, where
// cluster rings and focused views are centred.
/** How far titles away from the hovered one fade. */
const HOVER_FADE_ALPHA = 0.18;

/** Room around the titles when the overview is fitted to them. */
const OVERVIEW_FIT_PADDING = 1.18;
/**
 * The same for a library that never folds: its outlines pad well past the
 * titles and carry their names above them.
 */
const SPACIOUS_FIT_PADDING = 1.32;

// Zoom stops where a typical (median) title is this many times the view's
// height, close enough to look over a small poster's detail, and a little
// past the framing of the whole graph (ratio 1).
const MAX_POSTER_VIEW_SHARE = 2;
const MAX_ZOOM_OUT_RATIO = 1.5;

/**
 * The overview's typical title half-height, in pixels at ratio 1, from the
 * whole library's median title rather than the titles unfolded right now:
 * a neighbourhood folding or unfolding must never move the zoom limit, or
 * the camera is pulled back out mid-zoom. Measured as the sync sizes titles,
 * from the camera spacing at that moment.
 */
function overviewTypicalTitlePx(
  sigma: Sigma<NodeAttributes>,
  titleSize: number,
): number {
  const origin = sigma.graphToViewport({ x: 0, y: 0 });
  const along = sigma.graphToViewport({ x: 34, y: 0 });
  const spacing = Math.hypot(along.x - origin.x, along.y - origin.y);
  return (
    (sigma.scaleSize(1, 1) * graphDetailPosterSize(titleSize, spacing)) /
    sigma.scaleSize(1)
  );
}

function applyZoomLimits(
  sigma: Sigma<NodeAttributes>,
  graph: LibraryGraphStore,
  overviewTitlePx: number | null,
) {
  const camera = sigma.getCamera();
  camera.maxRatio = MAX_ZOOM_OUT_RATIO;
  const height = sigma.getContainer().offsetHeight;
  if (height <= 0) return;
  // A title's size is its on-screen half-height at ratio 1.
  let typicalPx = overviewTitlePx;
  if (typicalPx === null) {
    // Titles only: a folded neighbourhood is drawn far larger than a title.
    // The median, not the largest: the best-rated titles are drawn several
    // times the size of the rest.
    const sizes: number[] = [];
    graph.forEachNode((_key, attributes) => {
      if (attributes.collapsedClusterId !== undefined) return;
      sizes.push(attributes.size);
    });
    sizes.sort((a, b) => a - b);
    if (sizes.length > 0)
      typicalPx = sigma.scaleSize(sizes[sizes.length >> 1], 1);
  }
  // Set on the camera itself: `setSetting` refreshes every node, and this
  // runs each time a neighbourhood unfolds during a zoom.
  camera.minRatio =
    typicalPx !== null && typicalPx > 0
      ? Math.min(
          MAX_ZOOM_OUT_RATIO,
          (typicalPx * 2) / (MAX_POSTER_VIEW_SHARE * height),
        )
      : null;
}

// Panning keeps the view's centre over the titles' extent, widened by this
// share of its larger side (and at least the minimum, in graph units), so
// the graph cannot be dragged away into empty space.
const PAN_MARGIN_EXTENT_SHARE = 0.1;
const PAN_MARGIN_MIN = 200;

/** What says the drawn nodes are no longer the ones measured. */
const NODE_CHANGE_EVENTS = [
  "nodeAdded",
  "nodeDropped",
  "nodeAttributesUpdated",
  "eachNodeAttributesUpdated",
  "cleared",
] as const;

/**
 * Bounds the camera's centre to the graph's own extent. Sigma's pan
 * boundaries clamp to its node extent, which with `autoRescale: false` is the
 * viewport around the origin rather than the graph, so the camera is
 * constrained here instead. The extent is measured again only after the
 * graph changes. Returns the cleanup.
 */
function boundCameraToGraph(
  sigma: Sigma<NodeAttributes>,
  graph: LibraryGraphStore,
) {
  let extent: {
    minX: number;
    minY: number;
    maxX: number;
    maxY: number;
  } | null = null;
  let stale = true;
  const markStale = () => {
    stale = true;
  };
  for (const event of NODE_CHANGE_EVENTS) graph.on(event, markStale);
  const camera = sigma.getCamera();
  const validate = camera.validateState.bind(camera);
  camera.validateState = (state) => {
    const valid = validate(state);
    if (stale) {
      stale = false;
      extent = null;
      graph.forEachNode((_key, { x, y }) => {
        if (!extent) extent = { minX: x, minY: y, maxX: x, maxY: y };
        else {
          extent.minX = Math.min(extent.minX, x);
          extent.minY = Math.min(extent.minY, y);
          extent.maxX = Math.max(extent.maxX, x);
          extent.maxY = Math.max(extent.maxY, y);
        }
      });
    }
    const bounds = extent as typeof extent;
    if (!bounds) return valid;
    const margin = Math.max(
      PAN_MARGIN_MIN,
      Math.max(bounds.maxX - bounds.minX, bounds.maxY - bounds.minY) *
        PAN_MARGIN_EXTENT_SHARE,
    );
    const a = sigma.graphToFramedGraph({
      x: bounds.minX - margin,
      y: bounds.minY - margin,
    });
    const b = sigma.graphToFramedGraph({
      x: bounds.maxX + margin,
      y: bounds.maxY + margin,
    });
    // A view with no size yet has no projection to bound against.
    if (![a.x, a.y, b.x, b.y].every(Number.isFinite)) return valid;
    valid.x = Math.min(
      Math.max(valid.x, Math.min(a.x, b.x)),
      Math.max(a.x, b.x),
    );
    valid.y = Math.min(
      Math.max(valid.y, Math.min(a.y, b.y)),
      Math.max(a.y, b.y),
    );
    return valid;
  };
  return () => {
    for (const event of NODE_CHANGE_EVENTS) graph.off(event, markStale);
    camera.validateState = validate;
  };
}

function restCamera(sigma: Sigma<NodeAttributes>) {
  const origin = sigma.graphToFramedGraph({ x: 0, y: 0 });
  return { x: origin.x, y: origin.y, ratio: 1, angle: 0 };
}

/**
 * The strips of the graph's frame the legend covers, in pixels: its left
 * strip where it stands as a column, its bottom strip where it lies as a row
 * along the bottom on narrow screens.
 */
function legendCover(
  sigma: Sigma<NodeAttributes>,
  legend: HTMLElement | null,
): { left: number; bottom: number } {
  if (!legend) return { left: 0, bottom: 0 };
  const frame = sigma.getContainer().getBoundingClientRect();
  const box = legend.getBoundingClientRect();
  if (box.width === 0 || frame.width === 0) return { left: 0, bottom: 0 };
  const row = box.width > frame.width / 2;
  return row
    ? { left: 0, bottom: Math.max(0, frame.bottom - box.top) }
    : { left: Math.max(0, box.right - frame.left), bottom: 0 };
}

// The camera framing the nodes `include` keeps, with `padding` around them,
// in the part of the frame the legend leaves open, or null when it keeps
// none.
function framingCamera(
  sigma: Sigma<NodeAttributes>,
  graph: LibraryGraphStore,
  include: (attributes: NodeAttributes) => boolean,
  padding: number,
  legend: HTMLElement | null,
) {
  let minX = Number.POSITIVE_INFINITY;
  let minY = Number.POSITIVE_INFINITY;
  let maxX = Number.NEGATIVE_INFINITY;
  let maxY = Number.NEGATIVE_INFINITY;
  graph.forEachNode((_key, attributes) => {
    if (!include(attributes)) {
      return;
    }
    // A folded cluster sits at its centre but is drawn as its whole disc.
    const outline = attributes.hull ?? [
      { x: attributes.x as number, y: attributes.y as number },
    ];
    for (const graphPoint of outline) {
      const point = sigma.graphToFramedGraph(graphPoint);
      minX = Math.min(minX, point.x);
      minY = Math.min(minY, point.y);
      maxX = Math.max(maxX, point.x);
      maxY = Math.max(maxY, point.y);
    }
  });
  if (!Number.isFinite(minX)) {
    return null;
  }
  const x = (minX + maxX) / 2;
  const y = (minY + maxY) / 2;
  // Measure the titles' on-screen box with the camera on them at ratio 1,
  // so a wide view frames a wide graph by its width, not its larger side.
  const dimensions = sigma.getDimensions();
  const cover = legendCover(sigma, legend);
  // A legend wider or taller than half the frame is scrolled past, not
  // framed around.
  const left = cover.left < dimensions.width / 2 ? cover.left : 0;
  const bottom = cover.bottom < dimensions.height / 2 ? cover.bottom : 0;
  const width = dimensions.width - left;
  const height = dimensions.height - bottom;
  const cameraState = { x, y, ratio: 1, angle: 0 };
  const corner = sigma.framedGraphToViewport(
    { x: minX, y: minY },
    { cameraState },
  );
  const opposite = sigma.framedGraphToViewport(
    { x: maxX, y: maxY },
    { cameraState },
  );
  const fit =
    width > 0 && height > 0
      ? Math.max(
          Math.abs(opposite.x - corner.x) / width,
          Math.abs(opposite.y - corner.y) / height,
        )
      : Math.max(maxX - minX, maxY - minY);
  const ratio = Math.min(MAX_ZOOM_OUT_RATIO, Math.max(0.08, fit * padding));
  if (left === 0 && bottom === 0) return { x, y, ratio };
  // Move the box's centre from the frame's centre to the open part's.
  const settled = { x, y, ratio, angle: 0 };
  const centre = sigma.viewportToFramedGraph(
    { x: dimensions.width / 2, y: dimensions.height / 2 },
    { cameraState: settled },
  );
  const shifted = sigma.viewportToFramedGraph(
    {
      x: dimensions.width / 2 - left / 2,
      y: dimensions.height / 2 + bottom / 2,
    },
    { cameraState: settled },
  );
  return {
    x: x + shifted.x - centre.x,
    y: y + shifted.y - centre.y,
    ratio,
  };
}

/**
 * Fade every drawn title together. The renderer's node layer holds only
 * titles (folded neighbourhoods are transparent there and painted on the
 * overlay), so the layer's opacity stands for each title's.
 */
const SELECTION_HINTS: { attributes: (keyof NodeAttributes)[] } = {
  attributes: ["color", "size"],
};

function applyDetailOpacity(
  sigma: Sigma<NodeAttributes>,
  ref: { current: number },
  opacity: number,
) {
  ref.current = opacity;
  sigma.getStageCanvas().style.opacity = opacity >= 1 ? "" : String(opacity);
}

/**
 * The overview's poster geometry for one frame: graph coordinates to
 * viewport pixels, and graph sizes to pixel radii. Sigma's projection is
 * affine, so three projected points fix it exactly, and each title then
 * costs a few multiplications instead of the per-call matrix work and
 * allocations of `graphToViewport`.
 */
function viewportProjection(sigma: Sigma<NodeAttributes>): GraphProjection {
  const origin = sigma.graphToViewport({ x: 0, y: 0 });
  const alongX = sigma.graphToViewport({ x: 1, y: 0 });
  const alongY = sigma.graphToViewport({ x: 0, y: 1 });
  return {
    x0: origin.x,
    y0: origin.y,
    xx: alongX.x - origin.x,
    xy: alongX.y - origin.y,
    yx: alongY.x - origin.x,
    yy: alongY.y - origin.y,
    // Sizes scale linearly with the camera; the node reducer leaves them
    // as stored, so the stored size is the drawn one.
    sizeScale: sigma.scaleSize(1),
  };
}

/** Channels of the CSS colours `withAlpha` has resolved, one per theme
 * colour, so the set stays as small as the palette. */
const resolvedColorChannels = new Map<string, string>();

/** A colour's red, green and blue as `r, g, b`. Hex is read directly; any
 * other CSS colour (a palette's `color-mix`, say) is painted once onto a
 * one-pixel canvas and read back. */
function colorChannels(color: string): string {
  if (/^#[0-9a-f]{6}$/i.test(color)) {
    const value = Number.parseInt(color.slice(1), 16);
    return `${(value >> 16) & 255}, ${(value >> 8) & 255}, ${value & 255}`;
  }
  const known = resolvedColorChannels.get(color);
  if (known) return known;
  let channels = "122, 132, 153";
  const context = document
    .createElement("canvas")
    .getContext("2d", { willReadFrequently: true });
  if (context) {
    context.canvas.width = 1;
    context.canvas.height = 1;
    context.fillStyle = color;
    context.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = context.getImageData(0, 0, 1, 1).data;
    // A translucent colour is stored premultiplied; undo it so the colour
    // keeps its hue and the caller's alpha sets how strong it is.
    if (a > 0) {
      const scale = 255 / a;
      channels = `${Math.round(r * scale)}, ${Math.round(g * scale)}, ${Math.round(b * scale)}`;
    }
  }
  resolvedColorChannels.set(color, channels);
  return channels;
}

/** `color` at `alpha`, replacing any alpha of its own. */
function withAlpha(color: string, alpha: number): string {
  return `rgba(${colorChannels(color)}, ${alpha})`;
}

/**
 * The shortest arc that covers every angle, as a start and an end at or
 * after it. A band's titles can sit either side of wherever angles wrap.
 */
function coveringArc(angles: readonly number[]): {
  start: number;
  end: number;
} {
  const sorted = [...angles].sort((left, right) => left - right);
  let start = sorted[0] ?? 0;
  let largestGap = -1;
  for (let index = 0; index < sorted.length; index += 1) {
    const current = sorted[index];
    const next =
      index + 1 < sorted.length ? sorted[index + 1] : sorted[0] + Math.PI * 2;
    if (next - current > largestGap) {
      largestGap = next - current;
      start = next;
    }
  }
  return { start, end: start + Math.max(0, Math.PI * 2 - largestGap) };
}

function readCssColor(element: Element, name: string, fallback: string) {
  const value = getComputedStyle(element).getPropertyValue(name).trim();
  return value || fallback;
}

/**
 * A theme colour read once and kept until the theme changes. Reading one
 * every frame would recalculate styles after the frame's own DOM writes.
 */
function cachedCssColor(
  cache: Map<string, string>,
  element: Element,
  name: string,
  fallback: string,
) {
  let value = cache.get(name);
  if (value === undefined) {
    value = readCssColor(element, name, fallback);
    cache.set(name, value);
  }
  return value;
}

export type LibraryGraphViewProps = {
  facet: Facet;
  titles: readonly TitleRecord[];
  /**
   * Whether `titles` is the whole filtered catalog. While pages are still
   * loading the graph keeps showing the last complete set instead of
   * rebuilding on every page.
   */
  titlesComplete: boolean;
  allowOverviewPreview: boolean;
  totalTitles: number;
  loadedTitles?: number;
  libraryIds: readonly string[];
  selectedTitleId: string | null;
  contextPanelId?: string;
  controlsRef?: React.Ref<{ fit: () => void }>;
  /** Called with whether a graph is drawn, so its controls show only then. */
  onDrawnChange?: (drawn: boolean) => void;
  onSelectTitle: (title: TitleRecord) => void;
  onOpenOverview: (title: TitleRecord) => void;
  /** Refreshes the catalog listing after a title is added or requested. */
  onCatalogChanged?: () => Promise<void> | void;
};

type NeighborsData = {
  discoveryNeighbors?: DiscoveryNeighbors | null;
};

/**
 * The catalog as a graph: one node per title, sized by a chosen metric, linked
 * by weighted edges and grouped into labelled cluster hulls. The node set is
 * the catalog's current filtered titles; filtering prunes nodes and the layout
 * settles from where it was.
 */
export default function LibraryGraphView({
  facet,
  titles: currentTitles,
  titlesComplete,
  allowOverviewPreview,
  totalTitles,
  loadedTitles = currentTitles.length,
  libraryIds,
  selectedTitleId,
  contextPanelId,
  controlsRef,
  onDrawnChange,
  onSelectTitle,
  onOpenOverview,
  onCatalogChanged,
}: LibraryGraphViewProps) {
  const t = useTranslate();
  const containerRef = React.useRef<HTMLDivElement | null>(null);
  const overlayRef = React.useRef<HTMLCanvasElement | null>(null);
  const legendRef = React.useRef<HTMLUListElement | null>(null);
  // The title the last layout drew at the centre, drawn 1.35 times larger.
  const drawnCenterKeyRef = React.useRef<string | null>(null);
  // Genre zones are hidden while titles move and drawn once they settle.
  const zonesHiddenRef = React.useRef(false);
  const hullLabelRefs = React.useRef(new Map<number, HTMLButtonElement>());
  const sigmaRef = React.useRef<Sigma<NodeAttributes> | null>(null);
  const graphRef = React.useRef<LibraryGraphStore | null>(null);
  const linkStoreRef = React.useRef<LinkStore | null>(null);
  // The drawn graph indexed for the overlay; dropped whenever it changes.
  const sceneRef = React.useRef<GraphScene<NodeAttributes> | null>(null);
  const tweenFrameRef = React.useRef<number | null>(null);
  // Title names in a focused view fade in as the glide lands, so names do
  // not pile up while the posters are still flying out.
  const glideLabelAlphaRef = React.useRef(1);
  // When the view changes centre, the titles leaving it fade out under the
  // glide: the overlay is painted once without the titles that stay, and
  // that picture is drawn beneath the scene at a falling opacity.
  const afterimageRef = React.useRef<Afterimage | null>(null);
  const afterimageExcludeRef = React.useRef<ReadonlySet<string> | null>(null);
  // The overview frame's half-width in layout units; focused rings share it.
  const extentRef = React.useRef(220);
  // The focused node the camera last came to rest for; undefined before the
  // first drawing.
  const cameraCenterRef = React.useRef<string | null | undefined>(undefined);
  // Whether the overview fits its titles once its layout settles.
  const fitWhenSettledRef = React.useRef(false);
  // Bumped when a focused view's frame changes size, so its rings refit.
  const [focusFrameVersion, setFocusFrameVersion] = React.useState(0);
  const posterCacheRef = React.useRef(new Map<string, HTMLImageElement>());
  const posterZoomRef = React.useRef({
    ratio: Number.NaN,
    changedAt: Number.NEGATIVE_INFINITY,
    timer: 0,
  });
  const viewportNodesRef = React.useRef(new Set<string>());
  const viewportRelationsRef = React.useRef(new Map<number, GraphRelation>());
  const relationHitsRef = React.useRef<GraphRelationHit[]>([]);
  // The overview's typical title, measured at its last sync, which sets how
  // far it zooms in; null elsewhere.
  const overviewTitlePxRef = React.useRef<number | null>(null);
  // Whether the library is large enough to fold its neighbourhoods.
  const collapsingRef = React.useRef(false);
  const largeLayoutRef = React.useRef<LibraryGraphLayout | null>(null);
  const hoverableNodesRef = React.useRef(new Set<string>());
  const hoverIntentRef = React.useRef<ReturnType<
    typeof createGraphHoverIntent
  > | null>(null);
  const hoveredEdgeRef = React.useRef<{ from: string; to: string } | null>(
    null,
  );
  const transitionBlobsRef = React.useRef<NodeAttributes[]>([]);
  // How far the titles of unfolded neighbourhoods have faded in. One value
  // for every title: the renderer's node layer fades as a whole through its
  // canvas opacity, so a zoom never rewrites thousands of node colours.
  const detailOpacityRef = React.useRef(1);
  const posterSpritesRef = React.useRef<GraphPosterSprites | null>(null);
  // The title under the pointer and the titles one link from it, which stay
  // bright while the rest of the graph fades.
  const hoverFocusRef = React.useRef<{
    key: string;
    near: ReadonlySet<string>;
    accent: string;
  } | null>(null);
  const selectedTitleIdRef = React.useRef(selectedTitleId);
  const titlesByIdRef = React.useRef(new Map<string, TitleRecord>());
  const onSelectTitleRef = React.useRef(onSelectTitle);
  // A title picked in the graph opens once the graph has glided to it, so
  // the title's panel does not render over the glide.
  const pendingSelectRef = React.useRef<{
    title: TitleRecord;
    timer: number;
  } | null>(null);
  // Theme colours the overlay draws with; emptied when the theme changes.
  const themeColorsRef = React.useRef(new Map<string, string>());
  // Each neighbourhood name's size, measured once per name rather than every
  // frame between writes to the other names' positions.
  const hullLabelSizesRef = React.useRef(
    new WeakMap<HTMLElement, { text: string; w: number; h: number }>(),
  );
  // The node picked in the graph (owned or ghost) and the node keyboard focus
  // rests on; the overlay reads both while it draws.
  const selectedKeyRef = React.useRef<string | null>(null);
  const focusedKeyRef = React.useRef<string | null>(null);
  // The node a focused view is centred on, while the view is focused.
  const focusCenterRef = React.useRef<string | null>(null);
  const activateNodeRef = React.useRef<
    (key: string, openTitle: boolean) => void
  >(() => {});
  const ownedIndexRef = React.useRef<OwnedNodeIndex>(ownedNodeIndex([]));
  const expandTokenRef = React.useRef(0);
  const client = useClient();
  const auth = useAuth();
  const setGlobalStatus = useGlobalStatus();
  // After an Add, the acted-on ghost is marked as the title it became, and
  // the catalog listing is refreshed either way.
  const catalogChangedRef = React.useRef<
    (change: { addedTitleId: string | null }) => void
  >(() => {});
  const handleCatalogChanged = React.useCallback(
    (change: { addedTitleId: string | null }) => {
      catalogChangedRef.current(change);
    },
    [],
  );
  const moreLikeThisActions = useTitleMoreLikeThisActions({
    onCatalogChanged: handleCatalogChanged,
    canAddItems: hasAnyLibraryPermission(
      auth.user,
      LIBRARY_PERMISSIONS.manageTitles,
    ),
    canRequestItems: hasAnyLibraryPermission(
      auth.user,
      LIBRARY_PERMISSIONS.request,
    ),
  });

  const viewerId = auth.user?.id ?? "";
  const authLoading = auth.loading;
  // The complete unfiltered listing from the last visit, so the graph opens
  // up at once instead of waiting for the listing to page in again.
  const titlesCacheKey = viewerId
    ? libraryGraphCacheKey(
        viewerId,
        {
          facet,
          libraryIds,
        },
        "titles",
      )
    : null;
  const [cachedListing, setCachedListing] = React.useState<{
    key: string;
    titles: readonly TitleRecord[];
  } | null>(null);
  const cachedTitles =
    allowOverviewPreview &&
    titlesCacheKey !== null &&
    cachedListing?.key === titlesCacheKey
      ? cachedListing.titles
      : null;
  React.useEffect(() => {
    if (authLoading || !titlesCacheKey) return;
    const storage = browserCacheStore();
    if (!storage) return;
    let cancelled = false;
    void readCachedGraphTitles(
      storage,
      titlesCacheKey,
      browserCacheZstdCodec,
    ).then((stored) => {
      if (!cancelled && stored)
        setCachedListing({ key: titlesCacheKey, titles: stored });
    });
    return () => {
      cancelled = true;
    };
  }, [authLoading, titlesCacheKey]);
  // Titles to draw over: the live listing once complete, until then the
  // stored one when nothing filters it.
  const titlesReady = titlesComplete || cachedTitles !== null;

  const [titles, setTitles] = React.useState<readonly TitleRecord[] | null>(
    titlesComplete ? currentTitles : null,
  );
  if (!titlesComplete && cachedTitles && titles === null)
    setTitles(cachedTitles);
  // The last listing compared, so an unchanged refetch is compared once.
  const [seenTitles, setSeenTitles] = React.useState<
    readonly TitleRecord[] | null
  >(titlesComplete ? currentTitles : null);
  if (
    titlesComplete &&
    titles !== currentTitles &&
    seenTitles !== currentTitles
  ) {
    setSeenTitles(currentTitles);
    if (!titles || !sameTitleRecords(titles, currentTitles))
      setTitles(currentTitles);
  }
  const [result, setResult] = React.useState<LibraryGraphResult | null>(null);
  const [loadStatus, setLoadStatus] =
    React.useState<GraphLoadStatus>("pending");
  // What has been explored from the library this session; never persisted.
  const [traversal, setTraversal] = React.useState<
    TraversalState<DiscoveryItem>
  >(() => emptyTraversal<DiscoveryItem>());
  const [selectedKey, setSelectedKey] = React.useState<string | null>(null);
  const [selectionCardOpen, setSelectionCardOpen] = React.useState(true);
  const [focusedKey, setFocusedKey] = React.useState<string | null>(null);
  // Why each explored result sits next to the title it was found from, by
  // the pair of nodes their link joins.
  const [reasonsByPair, setReasonsByPair] = React.useState<
    ReadonlyMap<string, NeighborReason>
  >(() => new Map());
  // Replies already read this session, by facet and target key, so going
  // back to a title does not ask again.
  const neighborCacheRef = React.useRef(new Map<string, DiscoveryNeighbors>());
  const [expandingKey, setExpandingKey] = React.useState<string | null>(null);
  const [expandNotice, setExpandNotice] = React.useState<ExpandNotice | null>(
    null,
  );
  const expandedClusterIdsRef = React.useRef<ReadonlySet<number>>(new Set());
  const [expandedClusterIds, setExpandedClusterIds] = React.useState<
    ReadonlySet<number>
  >(() => new Set());
  const [selectedNeighborhoods, setSelectedNeighborhoods] = React.useState<
    ReadonlySet<number>
  >(() => new Set());
  const [hover, setHover] = React.useState<Hover | null>(null);

  const applySelection = React.useCallback(() => {
    const graph = graphRef.current;
    const container = containerRef.current;
    if (!graph || !container) {
      return;
    }
    const accent = readCssColor(container, "--scry-accent", "#5b64ff");
    const selected = selectedTitleIdRef.current;
    const selectedKey = selectedKeyRef.current;
    graph.updateEachNodeAttributes((key, attributes) => {
      const isSelected =
        selectedKey !== null
          ? key === selectedKey
          : attributes.titleId !== undefined && attributes.titleId === selected;
      return {
        ...attributes,
        color: isSelected
          ? accent
          : (attributes.unselectedColor ?? attributes.baseColor),
        size:
          (attributes.unselectedSize ?? attributes.baseSize) *
          (isSelected ? 1.35 : 1),
      };
    }, SELECTION_HINTS);
  }, []);

  React.useEffect(() => {
    selectedTitleIdRef.current = selectedTitleId;
    applySelection();
  }, [applySelection, selectedTitleId]);
  React.useEffect(() => {
    onSelectTitleRef.current = onSelectTitle;
  }, [onSelectTitle]);
  const flushPendingSelect = React.useCallback(() => {
    const pending = pendingSelectRef.current;
    if (!pending) {
      return;
    }
    pendingSelectRef.current = null;
    window.clearTimeout(pending.timer);
    onSelectTitleRef.current(pending.title);
  }, []);
  React.useEffect(
    () => () => {
      const pending = pendingSelectRef.current;
      if (pending) {
        window.clearTimeout(pending.timer);
        pendingSelectRef.current = null;
      }
    },
    [],
  );
  // A theme switch changes the colours the overlay drew with.
  React.useEffect(() => {
    const forget = () => {
      themeColorsRef.current.clear();
      sigmaRef.current?.scheduleRender();
    };
    const observer = new MutationObserver(forget);
    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ["class", "data-theme", "style"],
    });
    const scheme = window.matchMedia("(prefers-color-scheme: dark)");
    scheme.addEventListener("change", forget);
    return () => {
      observer.disconnect();
      scheme.removeEventListener("change", forget);
    };
  }, []);

  const libraryIdSignature = [...libraryIds].sort().join(",");

  // The graph covers the facet's selected libraries; filters only prune it.
  // It loads once per facet and library set, so a filter change keeps every
  // node where it was, and a filter that leaves no titles and is then cleared
  // does not load it again. A new facet or library set starts exploring
  // afresh.
  const sourceKey = `${facet}|${libraryIdSignature}`;
  // A graph is read again for another viewer, whose stored copy differs.
  const loadKey = `${sourceKey}|${viewerId}`;
  // A new facet or library set drops what was explored from the old one,
  // including a "More like this" still waiting on its reply.
  const [exploredSourceKey, setExploredSourceKey] = React.useState(sourceKey);
  if (exploredSourceKey !== sourceKey) {
    setExploredSourceKey(sourceKey);
    setSelectedNeighborhoods(new Set());
    // The old graph is not joined to the new listing while the new one loads.
    setResult(null);
    setLoadStatus("pending");
    // Cluster ids belong to one graph.
    setExpandedClusterIds(new Set());
    setTraversal(emptyTraversal<DiscoveryItem>());
    setReasonsByPair(new Map());
    setSelectedKey(null);
    setFocusedKey(null);
    setExpandingKey(null);
    setExpandNotice(null);
  }
  // Starts the exploration over: drops the explored titles, the pick and
  // focus, and retires any "More like this" reply still on its way.
  const resetExploration = React.useCallback(() => {
    invalidateExpansions(expandTokenRef);
    neighborCacheRef.current.clear();
    setReasonsByPair(new Map());
    setExpandedClusterIds(new Set());
    setTraversal(emptyTraversal<DiscoveryItem>());
    setSelectedKey(null);
    setFocusedKey(null);
    setExpandingKey(null);
    setExpandNotice(null);
  }, []);
  const loadedSourceKeyRef = React.useRef<string | null>(null);
  React.useEffect(() => {
    // Wait for the viewer: the stored graph is theirs alone.
    if (authLoading || loadedSourceKeyRef.current === loadKey) {
      return;
    }
    loadedSourceKeyRef.current = loadKey;
    invalidateExpansions(expandTokenRef);
    let cancelled = false;
    let settled = false;
    const request = {
      facet,
      libraryIds: libraryIdSignature ? libraryIdSignature.split(",") : [],
    };
    // The last graph read draws at once; the server is told which graph is
    // drawn, and its answer replaces it only when it is a different graph,
    // and is kept for the next visit. The cache read is bounded, so a stalled
    // IndexedDB never holds the network load back.
    const storage = viewerId ? browserCacheStore() : null;
    const cacheKey = libraryGraphCacheKey(viewerId, request);
    let shown: LibraryGraphResult | null = null;
    const cachedRead: Promise<void> = storage
      ? readCachedLibraryGraphWithin(
          storage,
          cacheKey,
          browserCacheZstdCodec,
        ).then(
          (cached) => {
            if (cancelled || settled || !cached) return;
            shown = cached;
            setResult(cached);
            setLoadStatus("loaded");
            resetExploration();
          },
          () => undefined,
        )
      : Promise.resolve();
    void cachedRead
      .then(() =>
        libraryGraphSourceForCatalog(client).load({ ...request, held: shown }),
      )
      .then((loaded) => {
        settled = true;
        const unchanged =
          loaded !== null &&
          shown !== null &&
          Boolean(loaded.viewKey) &&
          loaded.viewKey === shown.viewKey;
        if (!cancelled && !unchanged) {
          setResult(loaded);
          setLoadStatus(loaded ? "loaded" : "notBuilt");
          resetExploration();
        }
        if (storage && !unchanged)
          window.setTimeout(() => {
            void writeCachedLibraryGraph(
              storage,
              cacheKey,
              loaded,
              browserCacheZstdCodec,
            );
          }, 0);
      })
      .catch(() => {
        settled = true;
        // A graph already drawn from the cache stays up.
        if (!cancelled && shown === null) {
          setResult(null);
          setLoadStatus("failed");
          resetExploration();
        }
      });
    return () => {
      cancelled = true;
      // A load cut short is not a load: the next run starts it again.
      if (!settled && loadedSourceKeyRef.current === loadKey) {
        loadedSourceKeyRef.current = null;
      }
    };
  }, [
    authLoading,
    client,
    facet,
    libraryIdSignature,
    loadKey,
    resetExploration,
    viewerId,
  ]);

  // A complete listing that differs from the stored one is kept for next time.
  React.useEffect(() => {
    if (
      !titlesComplete ||
      !allowOverviewPreview ||
      !titlesCacheKey ||
      !titles ||
      titles === cachedTitles
    )
      return;
    const storage = browserCacheStore();
    if (!storage) return;
    const timer = window.setTimeout(() => {
      void writeCachedGraphTitles(
        storage,
        titlesCacheKey,
        titles,
        browserCacheZstdCodec,
      );
    }, 0);
    return () => window.clearTimeout(timer);
  }, [
    allowOverviewPreview,
    cachedTitles,
    titles,
    titlesCacheKey,
    titlesComplete,
  ]);

  const previewing =
    !titlesReady &&
    allowOverviewPreview &&
    (result?.nodes.length ?? 0) > LIBRARY_GRAPH_COLLAPSE_THRESHOLD;
  const overviewPreview = React.useMemo(
    () => (result && previewing ? libraryGraphOverviewPreview(result) : null),
    [result, previewing],
  );
  const incomingJoin = React.useMemo(
    () =>
      !result
        ? null
        : previewing
          ? overviewPreview
          : titlesReady && titles
            ? joinLibraryGraphToTitles(result, titles)
            : null,
    [result, titles, titlesReady, previewing, overviewPreview],
  );
  // Everything drawn is read from the graph that was laid out: while a large
  // graph's layout is worked out off the page's thread, the last graph stays
  // on screen with its own titles, neighbourhoods and layout.
  const incoming = React.useMemo(
    () =>
      incomingJoin && result
        ? {
            join: incomingJoin,
            traversal,
            graph: exploredGraph(incomingJoin.graph, traversal),
            clusters: result.clusters,
            previewing,
          }
        : null,
    [incomingJoin, result, traversal, previewing],
  );
  const laidOut = useLibraryGraphLayout(incoming);
  const largeLayout = laidOut?.layout ?? null;
  const shown = laidOut?.source ?? null;
  const join = shown?.join ?? null;
  const shownClusters = shown?.clusters;
  const [paintedJoin, setPaintedJoin] = React.useState<typeof join>(null);
  React.useEffect(() => {
    if (!join) return;
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => setPaintedJoin(join));
    });
    return () => cancelAnimationFrame(frame);
  }, [join]);
  const titlesById = React.useMemo(() => {
    const byId = new Map<string, TitleRecord>();
    for (const title of join?.titleBySubjectKey.values() ?? []) {
      byId.set(title.id, title);
    }
    return byId;
  }, [join]);
  const currentTitlesById = React.useMemo(
    () => new Map(currentTitles.map((title) => [title.id, title])),
    [currentTitles],
  );
  // Every key a title of the catalog listing is known by.
  const catalogIndex = React.useMemo(
    () => titleIndexByMatchKey(titles ?? []),
    [titles],
  );
  // Every node of the built graph by its target key, and each node whose
  // title is in the current listing by every key that title is known by: an
  // explored result that matches links to the node instead of joining as a
  // ghost. A node filtered out of the listing is known only by its target
  // key, so a result naming it another way, or a title added after the graph
  // was built, still joins as a ghost; such a ghost carries the local title it
  // resolved to and the card treats it as owned.
  const ownedIndex = React.useMemo(
    () =>
      ownedNodeIndex(
        (result?.nodes ?? []).map((node) => {
          const title = incomingJoin?.titleBySubjectKey.get(node.subjectKey);
          return {
            subjectKey: node.subjectKey,
            targetKey: node.targetKey,
            titleId: title?.id ?? null,
            matchKeys: title ? titleMatchKeys(title) : [],
          };
        }),
      ),
    [incomingJoin, result],
  );
  React.useEffect(() => {
    ownedIndexRef.current = ownedIndex;
  }, [ownedIndex]);
  // A ghost dropped from the exploration (cut back on the trail, or pruned at
  // the cap) is no longer picked or focused, so reaching it again later does
  // not reopen its card.
  if (
    selectedKey !== null &&
    isGhostSubjectKey(selectedKey) &&
    !traversal.ghostItems.has(selectedKey)
  ) {
    setSelectedKey(null);
  }
  if (
    focusedKey !== null &&
    isGhostSubjectKey(focusedKey) &&
    !traversal.ghostItems.has(focusedKey)
  ) {
    setFocusedKey(null);
  }
  // A focused view places its own titles, so it takes what was explored at
  // once and never waits for a layout.
  const explored = React.useMemo(
    () => (join ? exploredGraph(join.graph, traversal) : null),
    [join, traversal],
  );
  const exploredNodesByKey = React.useMemo(
    () =>
      new Map((explored?.nodes ?? []).map((node) => [node.subjectKey, node])),
    [explored],
  );
  // The picked node, while it is in the graph, is the one the view focuses
  // on: only it and what it links to are drawn. While its recommendations
  // load it is drawn alone, sliding to the centre; the request ending,
  // found or not, clears the wait in the same render that adds what it
  // found, and everything else is drawn around it.
  const waitingForFocus = selectedKey !== null && selectedKey === expandingKey;
  const soloKey =
    waitingForFocus && exploredNodesByKey.has(selectedKey) ? selectedKey : null;
  const settledFocusKey =
    selectedKey !== null &&
    !waitingForFocus &&
    exploredNodesByKey.has(selectedKey)
      ? selectedKey
      : null;
  const [heldFocusKey, setHeldFocusKey] = React.useState<string | null>(null);
  if (!waitingForFocus && heldFocusKey !== settledFocusKey) {
    setHeldFocusKey(settledFocusKey);
  }
  const focusCenterKey =
    soloKey ??
    (waitingForFocus
      ? heldFocusKey !== null && exploredNodesByKey.has(heldFocusKey)
        ? heldFocusKey
        : null
      : settledFocusKey);
  // The layout the drawing rests on, which is none in a focused view: one
  // that arrives there must not start its glide again.
  const overviewLayout = focusCenterKey === null ? largeLayout : null;
  const ghostItems =
    focusCenterKey === null && shown
      ? shown.traversal.ghostItems
      : traversal.ghostItems;
  // Every library size uses the packed neighbourhood layout; collapsing
  // follows the library's own size, and explored ghosts never tip it.
  const collapsing =
    (join?.graph.nodes.length ?? 0) > LIBRARY_GRAPH_COLLAPSE_THRESHOLD;
  React.useEffect(() => {
    largeLayoutRef.current = largeLayout;
    collapsingRef.current = collapsing;
  }, [largeLayout, collapsing]);
  const overview = React.useMemo(
    () =>
      shown
        ? displayedLibraryGraph(
            shown.graph,
            shown.previewing ? new Set() : expandedClusterIds,
            LIBRARY_GRAPH_COLLAPSE_THRESHOLD,
            shown.join.graph,
            selectedNeighborhoods,
          )
        : null,
    [expandedClusterIds, shown, selectedNeighborhoods],
  );
  const focusedGraph = React.useMemo(
    () =>
      explored && soloKey !== null
        ? soloGraphState(explored, soloKey)
        : explored && focusCenterKey !== null
          ? egoGraphState(explored, focusCenterKey)
          : null,
    [explored, focusCenterKey, soloKey],
  );
  const displayed = focusedGraph ?? overview;
  // A focused view's rings, inner first, each as sections around the circle:
  // library titles as one, recommendations by the neighbourhoods the server
  // found among the focused title's results, else by a shared genre or theme.
  const focusRings = React.useMemo(() => {
    if (focusCenterKey === null || !displayed) {
      return [];
    }
    const groups =
      traversal.expansions.find(
        (expansion) => expansion.anchor === focusCenterKey,
      )?.groups ?? [];
    const ghostKeys = new Set(
      displayed.nodes
        .filter((node) => node.ghost)
        .map((node) => node.subjectKey),
    );
    return egoRingGroups(displayed, focusCenterKey).map(
      (ring): RecommendationSection[] =>
        ring.length > 0 && ghostKeys.has(ring[0])
          ? recommendationSections(
              ring.map((key) => ({
                key,
                tags: traversal.ghostItems.get(key)?.canonicalTags,
              })),
              RECOMMENDATION_SECTION_LIMIT,
              groups,
            )
          : [{ tagKey: null, name: null, keys: ring }],
    );
  }, [displayed, focusCenterKey, traversal.expansions, traversal.ghostItems]);
  const recommendationBands = React.useMemo(
    () =>
      focusRings
        .flat()
        .filter((section) => section.name !== null)
        .map((section, index) => ({
          // Two neighbourhoods can carry the same label key.
          key: `${index}:${section.tagKey ?? ""}`,
          name: recommendationSectionName(section, t) ?? "",
          keys: section.keys,
          color: CLUSTER_COLORS[index % CLUSTER_COLORS.length],
        })),
    [focusRings, t],
  );
  const recommendationBandsRef = React.useRef(recommendationBands);
  React.useEffect(() => {
    recommendationBandsRef.current = recommendationBands;
  }, [recommendationBands]);
  // The neighbourhoods drawn as such: named, and big enough. Every other
  // cluster's titles, and unplaced ones, are only titles: no ring spot,
  // outline, name or colour of their own.
  const namedClusterIds = React.useMemo(
    () => libraryGraphNamedClusterIds(shownClusters ?? []),
    [shownClusters],
  );
  const namedClusterIdsRef = React.useRef(namedClusterIds);
  React.useEffect(() => {
    namedClusterIdsRef.current = namedClusterIds;
  }, [namedClusterIds]);
  const clusterOrder = React.useMemo(
    () =>
      (join?.graph.clusters ?? [])
        .map((cluster) => cluster.id)
        .filter((id) => namedClusterIds.has(id))
        .sort((a, b) => a - b),
    [join, namedClusterIds],
  );
  const groups = React.useMemo(() => {
    if (!join) {
      return [];
    }
    const counts = new Map<number, number>();
    for (const node of join.graph.nodes) {
      const id = namedClusterIds.has(node.clusterId)
        ? node.clusterId
        : UNPLACED_CLUSTER_ID;
      counts.set(id, (counts.get(id) ?? 0) + 1);
    }
    return Array.from(counts, ([id, count]) => ({
      id,
      count,
      name: libraryGraphGroupName(
        id,
        join.graph.clusters,
        join.titleBySubjectKey,
        t,
      ),
      color: clusterColor(id, clusterOrder),
      named: namedClusterIds.has(id),
    })).sort((a, b) =>
      a.id === UNPLACED_CLUSTER_ID
        ? 1
        : b.id === UNPLACED_CLUSTER_ID
          ? -1
          : a.id - b.id,
    );
  }, [clusterOrder, join, namedClusterIds, t]);
  // The groups shown by name: the named neighbourhoods, and the unplaced
  // titles when there are any.
  const shownGroups = React.useMemo(
    () =>
      groups.filter((group) => group.named || group.id === UNPLACED_CLUSTER_ID),
    [groups],
  );
  // Neighbourhoods are named and outlined only when there are several; one
  // neighbourhood is the whole library.
  const showsNeighbourhoods = groups.filter((group) => group.named).length > 1;
  const neighborhoodLegend =
    focusCenterKey !== null
      ? recommendationBands.map((band) => ({
          key: band.key,
          name: band.name,
          color: band.color,
          count: band.keys.length,
        }))
      : shownGroups.map((group) => ({
          key: String(group.id),
          name: group.name,
          color: group.color,
          count: group.count,
        }));
  const showsNeighbourhoodsRef = React.useRef(showsNeighbourhoods);
  React.useEffect(() => {
    showsNeighbourhoodsRef.current = showsNeighbourhoods;
  }, [showsNeighbourhoods]);
  const groupsRef = React.useRef(groups);
  React.useEffect(() => {
    groupsRef.current = groups;
  }, [groups]);

  const nodeLabel = React.useCallback(
    (node: GraphNode): string => {
      if (node.collapsedClusterId !== undefined) {
        return t("libraryGraph.collapsedCluster", {
          name: libraryGraphGroupName(
            node.collapsedClusterId,
            join?.graph.clusters ?? [],
            join?.titleBySubjectKey ?? new Map(),
            t,
          ),
          count: node.memberCount ?? 1,
        });
      }
      const item = node.ghost ? ghostItems.get(node.subjectKey) : undefined;
      if (item) {
        return discoveryItemDisplayTitle(item);
      }
      const title = join?.titleBySubjectKey.get(node.subjectKey);
      if (title) {
        return title.name;
      }
      return node.targetKey;
    },
    [join, t, ghostItems],
  );
  const keyboardNodes = React.useMemo<KeyboardNode[]>(
    () =>
      (displayed?.nodes ?? []).map((node) => ({
        key: node.subjectKey,
        // A focused view's arrow keys cycle through everything it shows.
        clusterId: focusCenterKey !== null ? 0 : node.clusterId,
        label: nodeLabel(node),
      })),
    [displayed, focusCenterKey, nodeLabel],
  );

  const drawOverlay = React.useCallback(() => {
    const sigma = sigmaRef.current;
    const graph = graphRef.current;
    const linkStore = linkStoreRef.current;
    const canvas = overlayRef.current;
    if (!sigma || !graph || !linkStore || !canvas) {
      return;
    }
    // setGraph renders synchronously while graph replacement is detached.
    // Preserve the overlay and its viewport cache until this store is back,
    // so temporary camera matrices cannot be mixed with the previous scene.
    if (sigma.getGraph() !== graph) return;
    const { width, height } = sigma.getDimensions();
    const ratio = window.devicePixelRatio || 1;
    if (
      canvas.width !== Math.round(width * ratio) ||
      canvas.height !== Math.round(height * ratio)
    ) {
      canvas.width = Math.round(width * ratio);
      canvas.height = Math.round(height * ratio);
      canvas.style.width = `${width}px`;
      canvas.style.height = `${height}px`;
    }
    const context = canvas.getContext("2d");
    if (!context) {
      return;
    }
    // Sharper poster variants wait until the zoom has rested briefly.
    const zoom = sigma.getCamera().ratio;
    const posterZoom = posterZoomRef.current;
    const now = performance.now();
    if (zoom !== posterZoom.ratio) {
      if (Number.isFinite(posterZoom.ratio)) {
        posterZoom.changedAt = now;
        window.clearTimeout(posterZoom.timer);
        posterZoom.timer = window.setTimeout(
          () => sigmaRef.current?.scheduleRender(),
          POSTER_UPGRADE_REST_MS,
        );
      }
      posterZoom.ratio = zoom;
    }
    const zoomResting = now - posterZoom.changedAt >= POSTER_UPGRADE_REST_MS;
    context.setTransform(ratio, 0, 0, ratio, 0, 0);
    context.clearRect(0, 0, width, height);
    const exclude = afterimageExcludeRef.current;
    const afterimage = afterimageRef.current;
    if (exclude === null && afterimage !== null && afterimage.alpha > 0) {
      context.save();
      context.setTransform(1, 0, 0, 1, 0, 0);
      context.globalAlpha = afterimage.alpha;
      context.drawImage(afterimage.canvas, 0, 0);
      context.restore();
    }

    const projection = viewportProjection(sigma);
    const { x0, y0, xx, xy, yx, yy, sizeScale } = projection;
    const project = (point: LayoutPoint): LayoutPoint =>
      projectGraphPoint(projection, point.x, point.y);
    const detailOpacity = detailOpacityRef.current;
    // Scale the margin with the title cloud instead of leaving a wide
    // screen-space border around tiny overview clusters.
    // A small library's outlines pad past its posters, which are sized in
    // layout units and so grow with the zoom.
    const spacious = !collapsingRef.current;
    const hullPadding = spacious
      ? Math.hypot(xx, xy) * SPACIOUS_HULL_PADDING
      : Math.min(
          HULL_PADDING_PX,
          Math.hypot(xx * HULL_PADDING_PX, xy * HULL_PADDING_PX),
        );
    const scene = (sceneRef.current ??= createGraphScene(graph, (clusterId) =>
      // A title in no named neighbourhood belongs to the unplaced zone.
      namedClusterIdsRef.current.has(clusterId)
        ? clusterId
        : UNPLACED_CLUSTER_ID,
    ));
    // Every title in view, in drawing order.
    const visibleNodes = new Map<
      string,
      GraphRelationNode & { attributes: NodeAttributes }
    >();
    let relationsVisible = false;
    scene.forEachInView(projection, width, height, (slot, point, size) => {
      const key = scene.keys[slot];
      if (exclude?.has(key)) return;
      const attributes = scene.attributes[slot];
      const opacity =
        attributes.collapsedClusterId !== undefined
          ? 1
          : graphRelationOpacity(size, detailOpacity);
      if (opacity > 0) relationsVisible = true;
      visibleNodes.set(key, { point, size, opacity, attributes });
    });
    // Where a title stands on screen, in view or not.
    const placeOf = (key: string) => {
      const seen = visibleNodes.get(key);
      if (seen) return seen;
      if (!graph.hasNode(key) || exclude?.has(key)) return undefined;
      const attributes = graph.getNodeAttributes(key);
      return {
        point: project(attributes),
        size: attributes.size * sizeScale,
        attributes,
      };
    };
    const drawZones: (() => void)[] = [];
    // Built once the titles are all drawn, on the first name that needs it,
    // so neighbourhood names can keep off them.
    let titleIndex: ReturnType<typeof createRectIndex> | null = null;
    const addZone = (attributes: NodeAttributes) => {
      const point = project(attributes);
      const size = attributes.size * sizeScale;
      if (
        point.x + size < 0 ||
        point.y + size < 0 ||
        point.x - size > width ||
        point.y - size > height
      )
        return;
      drawZones.push(() => {
        const color = attributes.baseColor;
        const hull = attributes.hull?.map(project);
        context.save();
        context.globalAlpha = attributes.detailOpacity ?? 1;
        context.beginPath();
        if (hull && hull.length > 2) {
          hull.forEach((point, index) => {
            if (index === 0) context.moveTo(point.x, point.y);
            else context.lineTo(point.x, point.y);
          });
        } else
          for (let i = 0; i < 24; i++) {
            const angle = (i * Math.PI) / 12;
            const radius = size * (1.12 + 0.04 * Math.sin(i * 2.3));
            const x = point.x + Math.cos(angle) * radius;
            const y = point.y + Math.sin(angle) * radius;
            if (i === 0) context.moveTo(x, y);
            else context.lineTo(x, y);
          }
        context.closePath();
        // The zone occludes aggregate connections beneath it; its mask
        // fades with the overview so detail links emerge continuously.
        context.save();
        context.globalCompositeOperation = "destination-out";
        context.fillStyle = "#000";
        context.strokeStyle = "#000";
        context.lineJoin = "round";
        context.lineWidth = hullPadding * 2;
        context.fill();
        context.stroke();
        context.restore();
        context.fillStyle = withAlpha(color, 0.1);
        context.fill();
        context.lineJoin = "round";
        context.lineWidth = hullPadding * 2;
        context.strokeStyle = withAlpha(color, 0.1);
        context.stroke();
        const count = Math.min(
          600,
          Math.max(24, Math.round((size * size) / 30)),
        );
        context.fillStyle = color;
        if (attributes.dots) {
          for (const dot of attributes.dots) {
            context.fillRect(
              x0 + xx * dot.x + yx * dot.y,
              y0 + xy * dot.x + yy * dot.y,
              1.5,
              2,
            );
          }
        } else
          for (let i = 0; i < count; i++) {
            const angle = i * 2.399963229728653;
            const radius = size * Math.sqrt((i + 0.5) / count);
            context.fillRect(
              point.x + Math.cos(angle) * radius,
              point.y + Math.sin(angle) * radius,
              1.5,
              2,
            );
          }
        const group = groupsRef.current.find(
          (group) => group.id === attributes.collapsedClusterId,
        );
        const name = group?.name ?? attributes.label;
        context.font = "600 12px system-ui, sans-serif";
        const halfWidth = context.measureText(name).width / 2 + 12;
        const y =
          (hull?.length
            ? Math.min(...hull.map((point) => point.y))
            : point.y - size * 1.15) - 16;
        context.beginPath();
        context.roundRect(point.x - halfWidth, y - 13, halfWidth * 2, 26, 13);
        context.fillStyle = cachedCssColor(
          themeColorsRef.current,
          canvas,
          "--scry-surfD",
          "#0b0e15",
        );
        context.fill();
        context.strokeStyle = color;
        context.lineWidth = 2;
        context.stroke();
        context.fillStyle = cachedCssColor(
          themeColorsRef.current,
          canvas,
          "--scry-ink2",
          "#e6e8ef",
        );
        context.textAlign = "center";
        context.textBaseline = "middle";
        context.fillText(name, point.x, y);
        context.restore();
      });
    };
    for (const slot of scene.collapsed)
      if (!exclude?.has(scene.keys[slot])) addZone(scene.attributes[slot]);
    const { links, style } = linkStore;
    const viewportNodes = new Set(visibleNodes.keys());
    const changedLinks = changedGraphViewportEdges(
      viewportNodesRef.current,
      viewportNodes,
      (key) => links.linksOf(key),
    );
    viewportNodesRef.current = viewportNodes;
    for (const index of changedLinks) {
      const link = links.link(index);
      if (!viewportNodes.has(link.from) || !viewportNodes.has(link.to))
        viewportRelationsRef.current.delete(index);
      else
        viewportRelationsRef.current.set(index, {
          key: String(index),
          from: link.from,
          to: link.to,
          kinds: link.kinds,
          ...style(link),
        });
    }
    const hoverFocus = hoverFocusRef.current;
    relationHitsRef.current =
      hoverFocus || !relationsVisible
        ? []
        : drawGraphRelations(
            context,
            viewportRelationsRef.current.values(),
            visibleNodes,
            null,
          );
    if (focusCenterRef.current === null)
      transitionBlobsRef.current.forEach(addZone);

    // Aggregate relations sit below every overview zone, including during
    // the detail crossfade. Posters are painted after all zones and bands.
    for (const draw of drawZones) draw();

    // Cluster hulls, padded by stroking the hull with a wide round pen.
    context.lineJoin = "round";
    context.lineCap = "round";
    const focusCenter = focusCenterRef.current;
    // Zones are drawn only at rest, and never into an afterimage.
    const zonesHidden = exclude !== null || zonesHiddenRef.current;
    // Neighbourhood names already placed this frame, so later ones step aside.
    const placedHullLabels: { x: number; y: number; w: number; h: number }[] =
      [];
    for (const group of groupsRef.current) {
      const label = hullLabelRefs.current.get(group.id);
      // A focused view draws no cluster hulls, and neither does a graph
      // with one neighbourhood, which would only outline everything. The
      // unplaced titles keep the zone their folded blob drew.
      if (
        zonesHidden ||
        focusCenter !== null ||
        !showsNeighbourhoodsRef.current ||
        !(group.named || group.id === UNPLACED_CLUSTER_ID) ||
        !scene.hasZone(group.id)
      ) {
        if (label) {
          label.style.visibility = "hidden";
        }
        continue;
      }
      const cachedHull = largeLayoutRef.current?.hulls.get(group.id);
      const hull = cachedHull
        ? cachedHull.map(project)
        : scene.zoneHull(group.id, projection);
      const opacity =
        1 -
        (transitionBlobsRef.current.find(
          (blob) => blob.collapsedClusterId === group.id,
        )?.detailOpacity ?? 0);
      if (label) label.style.opacity = String(opacity);
      context.save();
      context.globalAlpha = opacity;
      context.beginPath();
      if (hull.length === 1) {
        // One node, or several on one spot: a zero-length path strokes
        // nothing, so the hull is the padding circle around that point.
        context.arc(hull[0].x, hull[0].y, hullPadding, 0, Math.PI * 2);
      } else {
        hull.forEach((point, index) => {
          if (index === 0) {
            context.moveTo(point.x, point.y);
          } else {
            context.lineTo(point.x, point.y);
          }
        });
      }
      context.closePath();
      const tint = withAlpha(group.color, spacious ? 0.11 : 0.1);
      if (hull.length > 1) {
        // The padding band is painted only outside the outline, so the band
        // and the fill read as one even tint instead of a ring.
        const outline = new Path2D();
        hull.forEach((point, index) => {
          if (index === 0) outline.moveTo(point.x, point.y);
          else outline.lineTo(point.x, point.y);
        });
        outline.closePath();
        const outside = new Path2D();
        outside.rect(0, 0, width, height);
        outside.addPath(outline);
        context.save();
        context.clip(outside, "evenodd");
        context.strokeStyle = tint;
        context.lineWidth = hullPadding * 2;
        context.stroke(outline);
        context.restore();
      }
      context.fillStyle = tint;
      context.fill();
      if (label) {
        // In a large library the name sits where the neighbourhood's titles
        // are, at their median, not on the hull's rim: hulls stretch far
        // past their core and overlap each other. A small library's hulls
        // stand apart, so there the name sits on top of the rim.
        const middle = spacious ? null : scene.zoneMiddle(group.id, projection);
        const text = label.textContent ?? "";
        let size = hullLabelSizesRef.current.get(label);
        if (!size || size.text !== text) {
          size = {
            text,
            w: label.offsetWidth || 80,
            h: label.offsetHeight || 22,
          };
          hullLabelSizesRef.current.set(label, size);
        }
        const { w, h } = size;
        const clampX = (value: number) =>
          Math.min(Math.max(value, w / 2 + 4), width - w / 2 - 4);
        const clampY = (value: number) =>
          Math.min(Math.max(value, h / 2 + 4), height - h / 2 - 4);
        const top = hull.reduce(
          (highest, point) => Math.min(highest, point.y),
          Number.POSITIVE_INFINITY,
        );
        const baseX = middle
          ? middle.x
          : (Math.min(...hull.map((point) => point.x)) +
              Math.max(...hull.map((point) => point.x))) /
            2;
        const baseY = middle ? middle.y : top - hullPadding - h / 2 + 6;
        // A spot is clear when the name covers no title and no other name.
        const coversTitle = (cx: number, cy: number) =>
          (titleIndex ??= createRectIndex(
            Array.from(visibleNodes.values(), ({ point, size }) =>
              graphPosterBounds(point, size),
            ),
            width,
            height,
          )).overlaps(
            cx - w / 2 - 3,
            cy - h / 2 - 3,
            cx + w / 2 + 3,
            cy + h / 2 + 3,
          );
        const coversName = (cx: number, cy: number) =>
          placedHullLabels.some(
            (other) =>
              Math.abs(other.x - cx) < (other.w + w) / 2 + 4 &&
              Math.abs(other.y - cy) < (other.h + h) / 2 + 4,
          );
        // Search outward from the middle of the titles, rings of growing
        // radius, trying above first, for the nearest clear spot.
        let x = clampX(baseX);
        let y = clampY(baseY);
        let fallback: { x: number; y: number } | null = null;
        search: for (let ring = 0; ring <= HULL_LABEL_SEARCH_RINGS; ring += 1) {
          const spots = ring === 0 ? 1 : 16;
          for (let spot = 0; spot < spots; spot += 1) {
            const angle = -Math.PI / 2 + (spot * Math.PI * 2) / spots;
            const cx = clampX(
              baseX + Math.cos(angle) * ring * HULL_LABEL_SEARCH_STEP_PX,
            );
            const cy = clampY(
              baseY + Math.sin(angle) * ring * HULL_LABEL_SEARCH_STEP_PX,
            );
            if (coversName(cx, cy)) {
              continue;
            }
            fallback ??= { x: cx, y: cy };
            if (!coversTitle(cx, cy)) {
              x = cx;
              y = cy;
              break search;
            }
          }
          if (ring === HULL_LABEL_SEARCH_RINGS && fallback) {
            // Nowhere clear nearby: at least keep off the other names.
            x = fallback.x;
            y = fallback.y;
          }
        }
        x = Math.round(x);
        y = Math.round(y);
        placedHullLabels.push({ x, y, w, h });
        label.style.borderColor = withAlpha(group.color, 0.85);
        label.style.visibility = "visible";
        label.style.transform = `translate(${x}px, ${y}px) translate(-50%, -50%)`;
      }
      context.restore();
    }

    // In a focused view, a tinted band behind each group of recommendations
    // that share a genre or theme, around the title drawn at the centre.
    const bandCenterKey = drawnCenterKeyRef.current;
    const bandCenter =
      !zonesHidden && focusCenter !== null && bandCenterKey !== null
        ? placeOf(bandCenterKey)?.point
        : undefined;
    // Where each band's name goes: just outside the band, midway along it.
    const bandLabels: { text: string; x: number; y: number; color: string }[] =
      [];
    if (bandCenter) {
      for (const band of recommendationBandsRef.current) {
        let inner = Infinity;
        let outer = 0;
        let pad = 0;
        const angles: number[] = [];
        for (const key of band.keys) {
          const place = placeOf(key);
          if (!place) {
            continue;
          }
          const { point, size } = place;
          const radius = Math.hypot(
            point.x - bandCenter.x,
            point.y - bandCenter.y,
          );
          angles.push(
            Math.atan2(point.y - bandCenter.y, point.x - bandCenter.x),
          );
          inner = Math.min(inner, radius);
          outer = Math.max(outer, radius);
          pad = Math.max(
            pad,
            Math.hypot(size * GRAPH_POSTER_ASPECT_RATIO, size) + 6,
          );
        }
        if (outer === 0) {
          continue;
        }
        const { start, end } = coveringArc(angles);
        const spread = pad / Math.max(outer, 1);
        context.beginPath();
        context.arc(
          bandCenter.x,
          bandCenter.y,
          outer + pad,
          start - spread,
          end + spread,
        );
        context.arc(
          bandCenter.x,
          bandCenter.y,
          Math.max(0, inner - pad),
          end + spread,
          start - spread,
          true,
        );
        context.closePath();
        context.fillStyle = withAlpha(band.color, 0.14);
        context.fill();
        context.strokeStyle = withAlpha(band.color, 0.45);
        context.lineWidth = 1;
        context.stroke();
        const middle = (start + end) / 2;
        const labelRadius = outer + pad + 12;
        bandLabels.push({
          text: band.name,
          x: bandCenter.x + Math.cos(middle) * labelRadius,
          y: bandCenter.y + Math.sin(middle) * labelRadius,
          color: band.color,
        });
      }
    }

    // Active connections stay above zone fills and masks. Poster artwork
    // still covers crossing lines, keeping the title cards legible.
    if (hoverFocus)
      relationHitsRef.current = drawGraphRelations(
        context,
        viewportRelationsRef.current.values(),
        visibleNodes,
        hoverFocus,
      );

    // Posters over the nodes large enough on screen to show one. A focused
    // view, and a library too small to fold, show every title's poster.
    const minPosterRadius =
      cameraCenterRef.current != null || !collapsingRef.current
        ? 0
        : MIN_POSTER_RADIUS_PX;
    const admitPoster = createGraphPosterAdmission(
      width,
      height,
      0,
      Number.POSITIVE_INFINITY,
    );
    const visiblePosters = new Set<string>();
    const hoverableNodes = new Set<string>();
    visibleNodes.forEach(({ attributes, point, size: radius }, key) => {
      const url = attributes.posterUrl;
      if (!url) {
        return;
      }
      const threshold = minPosterRadius * 0.7;
      const posterOpacity = graphPosterArtworkOpacity(radius, minPosterRadius);
      if (radius < threshold || !admitPoster(point, radius)) {
        return;
      }
      // Load the variant this size needs once the zoom rests; until then
      // a loaded smaller or larger one stands in, so a zoom never fetches,
      // decodes and cuts each poster at every size it passes through.
      const urls = graphPosterUrls(url, radius, ratio);
      const ready = (image: HTMLImageElement | undefined) =>
        image?.complete && image.naturalWidth > 0 ? image : undefined;
      const sprites = (posterSpritesRef.current ??= createGraphPosterSprites(
        () => sigmaRef.current?.scheduleRender(),
      ));
      let image: HTMLImageElement | undefined;
      for (const candidate of urls) {
        const loaded = ready(posterCacheRef.current.get(candidate));
        if (loaded && sprites.artwork(loaded)) {
          image = loaded;
          visiblePosters.add(candidate);
          break;
        }
      }
      // A poster's thumbnail stays in the working set while it is in view,
      // drawn or not, so the next zoom always has it to stand in.
      const thumbnail = graphPosterVariantUrls(url).w70;
      if (!image || posterCacheRef.current.has(thumbnail)) {
        visiblePosters.add(thumbnail);
      }
      if (zoomResting) visiblePosters.add(urls[0]);
      if (!image) {
        return;
      }
      const alpha = context.globalAlpha;
      const hoverFocus = hoverFocusRef.current;
      if (hoverFocus && !hoverFocus.near.has(key)) {
        context.globalAlpha = HOVER_FADE_ALPHA;
      }
      context.globalAlpha *= posterOpacity;
      const drawn = drawGraphPoster(
        context,
        sprites,
        image,
        point,
        radius,
        cachedCssColor(
          themeColorsRef.current,
          canvas,
          "--scry-surfD",
          "#0b0e15",
        ),
      );
      if (graphPosterHoverable(radius, posterOpacity, drawn)) {
        hoverableNodes.add(key);
      }
      context.globalAlpha = alpha;
      // The title at the centre of a focused view needs no selection ring.
      const atCentre =
        focusCenterRef.current !== null && key === drawnCenterKeyRef.current;
      if (
        !atCentre &&
        (selectedKeyRef.current !== null
          ? key === selectedKeyRef.current
          : attributes.titleId &&
            attributes.titleId === selectedTitleIdRef.current)
      ) {
        traceGraphPoster(context, point, radius, 2);
        context.lineWidth = 3;
        context.strokeStyle = cachedCssColor(
          themeColorsRef.current,
          canvas,
          "--scry-accent",
          "#5b64ff",
        );
        context.stroke();
      }
    });

    prepareGraphPosterImages(
      posterCacheRef.current,
      visiblePosters,
      () => sigmaRef.current?.scheduleRender(),
      undefined,
      undefined,
      undefined,
      {
        isLarge: isOriginalGraphPosterUrl,
        isThumbnail: isThumbnailGraphPosterUrl,
      },
    );
    hoverableNodesRef.current = hoverableNodes;
    if (
      hoverFocusRef.current &&
      !hoverableNodes.has(hoverFocusRef.current.key)
    ) {
      hoverFocusRef.current = null;
      setHover(null);
      sigma.getContainer().style.cursor = "";
      sigma.scheduleRefresh({
        partialGraph: { nodes: graph.nodes() },
        skipIndexation: true,
      });
    }
    const hoveredEdge = hoveredEdgeRef.current;
    if (
      hoveredEdge &&
      (!hoverableNodes.has(hoveredEdge.from) ||
        !hoverableNodes.has(hoveredEdge.to))
    ) {
      hoveredEdgeRef.current = null;
      setHover(null);
    }

    // Ghosts wear a dashed ring so they read apart from library titles.
    const muted = cachedCssColor(
      themeColorsRef.current,
      canvas,
      "--scry-muted2",
      UNPLACED_COLOR,
    );
    context.save();
    context.setLineDash([3, 3]);
    context.lineWidth = 1.5;
    context.strokeStyle = muted;
    for (const slot of scene.ghosts) {
      if (exclude?.has(scene.keys[slot])) continue;
      const attributes = scene.attributes[slot];
      const point = project(attributes);
      const radius = attributes.size * sizeScale;
      if (
        point.x < -radius ||
        point.y < -radius ||
        point.x > width + radius ||
        point.y > height + radius
      ) {
        continue;
      }
      traceGraphPoster(context, point, radius, 2);
      context.stroke();
    }
    context.restore();

    // A focused view names the nodes it shows, each label pointing away
    // from the centre so the ring stays clear; a hovered overview title
    // names itself and its links the same way, pointing away from it.
    // Labels are placed centre first, then the keyboard-focused node, then
    // outward; one that would overlap a placed label is left off, and the
    // hover card names it.
    const labelCenter = focusCenter ?? hoverFocusRef.current?.key ?? null;
    const centerPoint = (labelCenter !== null
      ? placeOf(labelCenter)?.point
      : undefined) ?? {
      x: width / 2,
      y: height / 2,
    };
    if (graph.order > 0) {
      context.save();
      context.textBaseline = "middle";
      context.lineJoin = "round";
      context.lineWidth = 3;
      context.strokeStyle = cachedCssColor(
        themeColorsRef.current,
        canvas,
        "--scry-surfD",
        "#0b0e15",
      );
      context.fillStyle = cachedCssColor(
        themeColorsRef.current,
        canvas,
        "--scry-ink2",
        "#e6e8ef",
      );
      const keyboardKey = focusedKeyRef.current;
      // The overview names no titles until one is hovered; then it names
      // the titles that one links to. The hover card names the hovered one.
      const hoverNamed = focusCenter === null ? hoverFocusRef.current : null;
      const order: string[] = [];
      const nameable = focusCenter !== null ? scene.keys : hoverNamed?.near;
      for (const key of nameable ?? []) {
        if (key === hoverNamed?.key) continue;
        const place = placeOf(key);
        if (!place || place.attributes.collapsedClusterId !== undefined)
          continue;
        const { point } = place;
        if (
          focusCenter !== null ||
          (point.x >= 0 &&
            point.y >= 0 &&
            point.x <= width &&
            point.y <= height)
        ) {
          order.push(key);
        }
      }
      const rank = (key: string) =>
        key === focusCenter ? 0 : key === keyboardKey ? 1 : 2;
      const distance = (key: string) => {
        const point = placeOf(key)?.point;
        return point
          ? Math.hypot(point.x - centerPoint.x, point.y - centerPoint.y)
          : 0;
      };
      order.sort(
        (a, b) =>
          rank(a) - rank(b) ||
          // Small posters need their names most in the overview.
          (focusCenter === null
            ? (graph.getNodeAttribute(a, "size") as number) -
              (graph.getNodeAttribute(b, "size") as number)
            : 0) ||
          distance(a) - distance(b) ||
          (a < b ? -1 : a > b ? 1 : 0),
      );
      const placed: {
        left: number;
        top: number;
        right: number;
        bottom: number;
      }[] = placedHullLabels.map(({ x, y, w, h }) => ({
        left: x - w / 2,
        top: y - h / 2,
        right: x + w / 2,
        bottom: y + h / 2,
      }));
      // Band names first, as pills kept on the canvas; node labels give way
      // to them.
      context.font = "700 12px system-ui, sans-serif";
      context.textAlign = "center";
      for (const label of bandLabels) {
        const half = context.measureText(label.text).width / 2 + 8;
        const x = Math.min(Math.max(label.x, half + 4), width - half - 4);
        const y = Math.min(Math.max(label.y, 14), height - 14);
        const box = {
          left: x - half,
          top: y - 10,
          right: x + half,
          bottom: y + 10,
        };
        context.beginPath();
        context.roundRect(box.left, box.top, half * 2, 20, 10);
        context.fillStyle = cachedCssColor(
          themeColorsRef.current,
          canvas,
          "--scry-surfD",
          "#0b0e15",
        );
        context.fill();
        context.fillStyle = withAlpha(label.color, 0.25);
        context.fill();
        context.lineWidth = 1;
        context.strokeStyle = label.color;
        context.stroke();
        context.fillStyle = cachedCssColor(
          themeColorsRef.current,
          canvas,
          "--scry-ink2",
          "#e6e8ef",
        );
        context.fillText(label.text, x, y);
        placed.push(box);
      }
      context.lineWidth = 3;
      context.strokeStyle = cachedCssColor(
        themeColorsRef.current,
        canvas,
        "--scry-surfD",
        "#0b0e15",
      );
      context.fillStyle = cachedCssColor(
        themeColorsRef.current,
        canvas,
        "--scry-ink2",
        "#e6e8ef",
      );
      const labelAlpha = focusCenter !== null ? glideLabelAlphaRef.current : 1;
      for (const key of order) {
        context.globalAlpha = detailOpacity * labelAlpha;
        const place = placeOf(key);
        const raw = place?.attributes.label;
        if (!place || !raw) {
          continue;
        }
        const { point, size: radius } = place;
        const text =
          raw.length > FOCUS_LABEL_MAX_CHARS
            ? `${raw.slice(0, FOCUS_LABEL_MAX_CHARS - 1).trimEnd()}\u2026`
            : raw;
        const isCenter = key === focusCenter;
        context.font = isCenter
          ? "600 13px system-ui, sans-serif"
          : "500 11px system-ui, sans-serif";
        const lineHeight = isCenter ? 15 : 13;
        const textWidth = context.measureText(text).width;
        const dx = point.x - centerPoint.x;
        const dy = point.y - centerPoint.y;
        let x = point.x;
        let y = point.y;
        let left: number;
        if (isCenter || Math.abs(dx) < radius) {
          // The centre, and nodes straight above or below it, carry their
          // label under (or over) them.
          context.textAlign = "center";
          // Clear of the poster's ring, with room to breathe.
          y += (dy < 0 ? -1 : 1) * (radius + 12 + lineHeight / 2);
          left = x - textWidth / 2;
        } else {
          context.textAlign = dx > 0 ? "left" : "right";
          x += (dx > 0 ? 1 : -1) * (radius + 5);
          left = dx > 0 ? x : x - textWidth;
        }
        const box = {
          left: left - 2,
          top: y - lineHeight / 2,
          right: left + textWidth + 2,
          bottom: y + lineHeight / 2,
        };
        if (
          !isCenter &&
          (box.left < 0 ||
            box.right > width ||
            box.top < 0 ||
            box.bottom > height ||
            placed.some(
              (other) =>
                box.left < other.right &&
                box.right > other.left &&
                box.top < other.bottom &&
                box.bottom > other.top,
            ))
        ) {
          continue;
        }
        placed.push(box);
        context.strokeText(text, x, y);
        context.fillText(text, x, y);
      }
      context.restore();
    }

    // The keyboard focus ring.
    const focused = focusedKeyRef.current;
    const focusPlace = focused ? placeOf(focused) : undefined;
    if (focusPlace) {
      traceGraphPoster(context, focusPlace.point, focusPlace.size, 5);
      context.lineWidth = 2;
      context.strokeStyle = cachedCssColor(
        themeColorsRef.current,
        canvas,
        "--scry-ink2",
        "#e6e8ef",
      );
      context.stroke();
    }
  }, []);

  // One renderer for the life of the view.
  React.useEffect(() => {
    const container = containerRef.current;
    if (!container) {
      return;
    }
    const posterZoom = posterZoomRef.current;
    const graph: LibraryGraphStore = new Graph<NodeAttributes>({
      type: "undirected",
      multi: false,
    });
    const sigma = new Sigma<NodeAttributes>(graph, container, {
      primitives: {
        nodes: {
          shapes: [
            sdfRectangle({
              aspectRatio: GRAPH_POSTER_ASPECT_RATIO,
              cornerRadius: GRAPH_POSTER_CORNER_RADIUS_RATIO,
            }),
          ],
        },
      },
      styles: {
        nodes: {
          ...DEFAULT_STYLES.nodes,
          shape: "rectangle",
          backdropVisibility: "hidden",
          // The delayed application hover owns highlighting; native hover
          // must not reorder the node buffers during a passing swipe.
          depth: "nodes",
          size: { attribute: "size" },
        },
        // Relations are painted from the visible adjacency cache on the
        // overlay. Their fades must not re-upload the full WebGL edge buffer.
        edges: { ...DEFAULT_STYLES.edges, visibility: "hidden" },
      },
      settings: {
        // The view can sit in a hidden drawer (narrow screens with a title
        // open), where the container has no size; sigma must not throw there.
        allowInvalidContainer: true,
        renderLabels: false,
        renderEdgeLabels: false,
        enableEdgeEvents: false,
        autoRescale: false,
        gestureTarget: "graph",
        // Small, quick steps per wheel or trackpad event, so zooming reads
        // as one smooth motion rather than a jump between fixed levels.
        zoomingRatio: 1.1,
        zoomDuration: 90,
        // Scale the fixed geometry together; moving titles during zoom
        // breaks the camera's cursor anchor and forces graph reindexing.
        zoomToSizeRatioFunction: (ratio) => ratio,
      },
      // Sigma merges what this returns over the node's display data, so
      // return only the overrides: copying the whole data here as well
      // doubles the per-node cost of every full refresh.
      nodeReducer: (key, _attributes, node) => {
        if (node.collapsedClusterId !== undefined) return COLLAPSED_NODE;
        const focus = hoverFocusRef.current;
        if (!focus) return NO_NODE_OVERRIDES;
        return focus.near.has(key)
          ? HOVER_NEAR_NODE
          : {
              color: withAlpha(node.baseColor, HOVER_FADE_ALPHA),
              zIndex: 0,
            };
      },
    });
    graphRef.current = graph;
    linkStoreRef.current = {
      links: new GraphAdjacency(),
      style: () => ({ size: 0, color: "" }),
    };
    sceneRef.current = null;
    const dropScene = () => {
      sceneRef.current = null;
    };
    for (const event of NODE_CHANGE_EVENTS) graph.on(event, dropScene);
    sigmaRef.current = sigma;
    const hoverIntent = createGraphHoverIntent();
    hoverIntentRef.current = hoverIntent;
    let latestPointer: { x: number; y: number } | null = null;

    sigma.on("afterRender", drawOverlay);
    sigma.on("resize", () =>
      applyZoomLimits(sigma, sigma.getGraph(), overviewTitlePxRef.current),
    );
    const unboundCamera = boundCameraToGraph(sigma, graph);
    // Ctrl-click (Cmd-click on a Mac) also opens the title's panel; a plain
    // click only focuses the graph on it.
    sigma.on("clickNode", ({ node, event }) => {
      const original = event.original;
      activateNodeRef.current(
        node,
        "ctrlKey" in original && (original.ctrlKey || original.metaKey),
      );
    });
    sigma.on("enterNode", ({ node, event }) => {
      if (!hoverableNodesRef.current.has(node)) return;
      hoverIntent.enter(node, () => {
        if (
          sigmaRef.current !== sigma ||
          sigma.getGraph() !== graph ||
          !graph.hasNode(node) ||
          !hoverableNodesRef.current.has(node)
        )
          return;
        hoveredEdgeRef.current = null;
        const attributes = graph.getNodeAttributes(node);
        if (latestPointer) {
          const containerBox = container.getBoundingClientRect();
          const box = graphPosterBounds(
            sigma.graphToViewport(attributes),
            sigma.scaleSize(
              sigma.getNodeDisplayData(node)?.size ?? attributes.size,
            ),
          );
          const x = latestPointer.x - containerBox.left;
          const y = latestPointer.y - containerBox.top;
          if (x < box.left || x > box.right || y < box.top || y > box.bottom)
            return;
        }
        hoverFocusRef.current = {
          key: node,
          near: new Set([
            node,
            ...(linkStoreRef.current?.links.neighbors(node) ?? []),
          ]),
          accent: readCssColor(container, "--scry-accent", "#5b64ff"),
        };
        sigma.refresh({
          partialGraph: { nodes: graph.nodes() },
          skipIndexation: true,
        });
        setHover({
          kind: "node",
          key: node,
          x: event.x,
          y: event.y,
          lines: [attributes.label],
        });
        container.style.cursor = "pointer";
      });
    });
    sigma.on("leaveNode", ({ node }) => {
      hoverIntent.leave(node);
      if (hoverFocusRef.current?.key !== node) return;
      hoverFocusRef.current = null;
      sigma.refresh({
        partialGraph: { nodes: graph.nodes() },
        skipIndexation: true,
      });
      setHover(null);
      container.style.cursor = "";
    });
    const clearEdgeHover = () => {
      if (!hoveredEdgeRef.current) return;
      hoveredEdgeRef.current = null;
      setHover(null);
    };
    let edgeHoverFrame: number | null = null;
    const moveEdgeHover = (event: MouseEvent) => {
      // Track the live pointer even if GPU picking reports its leave late.
      latestPointer = { x: event.clientX, y: event.clientY };
      if (edgeHoverFrame !== null) cancelAnimationFrame(edgeHoverFrame);
      edgeHoverFrame = requestAnimationFrame(() => {
        edgeHoverFrame = null;
        if (hoverFocusRef.current || sigma.getCamera().isAnimating()) {
          clearEdgeHover();
          return;
        }
        const bounds = container.getBoundingClientRect();
        const point = {
          x: event.clientX - bounds.left,
          y: event.clientY - bounds.top,
        };
        const hit = hitGraphRelation(
          relationHitsRef.current,
          point,
          hoverableNodesRef.current,
        );
        if (!hit) {
          clearEdgeHover();
          return;
        }
        const current = hoveredEdgeRef.current;
        if (current?.from === hit.from && current.to === hit.to) return;
        hoveredEdgeRef.current = { from: hit.from, to: hit.to };
        setHover({
          kind: "edge",
          from: hit.from,
          to: hit.to,
          ...point,
          lines: hit.kinds,
        });
      });
    };
    container.addEventListener("mousemove", moveEdgeHover);
    container.addEventListener("mouseleave", clearEdgeHover);
    container.addEventListener("mouseleave", hoverIntent.cancel);
    // A touch never leaves a node, so the tooltip goes when the finger lifts.
    const clearHover = () => {
      hoverIntent.cancel();
      setHover(null);
    };
    container.addEventListener("touchend", clearHover);
    container.addEventListener("touchcancel", clearHover);

    const resizeObserver = new ResizeObserver(() => {
      if (container.offsetWidth === 0 || container.offsetHeight === 0) {
        return;
      }
      sigma.resize();
      sigma.refresh();
      if (focusCenterRef.current !== null) {
        setFocusFrameVersion((version) => version + 1);
      }
    });
    resizeObserver.observe(container);

    return () => {
      resizeObserver.disconnect();
      container.removeEventListener("mousemove", moveEdgeHover);
      container.removeEventListener("mouseleave", clearEdgeHover);
      container.removeEventListener("mouseleave", hoverIntent.cancel);
      hoverIntent.cancel();
      hoverIntentRef.current = null;
      if (edgeHoverFrame !== null) cancelAnimationFrame(edgeHoverFrame);
      container.removeEventListener("touchend", clearHover);
      container.removeEventListener("touchcancel", clearHover);
      if (tweenFrameRef.current !== null) {
        window.cancelAnimationFrame(tweenFrameRef.current);
        tweenFrameRef.current = null;
      }
      window.clearTimeout(posterZoom.timer);
      unboundCamera();
      sigma.kill();
      sigmaRef.current = null;
      graphRef.current = null;
      linkStoreRef.current = null;
      sceneRef.current = null;
    };
  }, [drawOverlay]);

  // Sync the drawn graph. The overview lets its force layout settle from the
  // last positions; a focused view sets the focused node's neighbours on
  // rings round it. Either way nodes already drawn glide to their new place.
  React.useEffect(() => {
    const sigma = sigmaRef.current;
    const graph = graphRef.current;
    if (
      !sigma ||
      !graph ||
      !displayed ||
      !join ||
      (focusCenterKey === null && !overviewLayout)
    ) {
      return;
    }
    const centerKey = focusCenterKey;
    const previousCenterKey = drawnCenterKeyRef.current;
    drawnCenterKeyRef.current = centerKey;
    // Titles leaving the drawing fade out from where they stood: painted as
    // the view stands, before it learns of the new layout. Beside a picked
    // title drawn alone while it loads, they clear quickly.
    const staying = new Set(displayed.nodes.map((node) => node.subjectKey));
    const leaving =
      centerKey !== previousCenterKey ||
      sigma.getGraph().someNode((key) => !staying.has(key));
    // Only a glide shows them fading. Neighbourhoods folding in a zoomed
    // overview move nothing, and painting the overlay again for a picture
    // that is thrown away would cost a frame of the zoom.
    const glides =
      leaving &&
      (centerKey !== null ||
        previousCenterKey !== null ||
        displayed.nodes.some(({ subjectKey }) => {
          if (!graph.hasNode(subjectKey)) return false;
          const { x, y } = graph.getNodeAttributes(subjectKey);
          const target = overviewLayout?.positions.get(subjectKey);
          return x !== target?.x || y !== target.y;
        }));
    if (leaving && !glides) {
      // The hover ends with the drawing it was over.
      if (hoverFocusRef.current || hoveredEdgeRef.current) {
        setHover(null);
        sigma.getContainer().style.cursor = "";
      }
    } else if (glides) {
      afterimageRef.current = captureAfterimage(
        overlayRef.current,
        afterimageExcludeRef,
        staying,
        drawOverlay,
      );
      if (afterimageRef.current)
        afterimageRef.current.span = soloKey !== null ? 1 / 3 : 1;
    }
    titlesByIdRef.current = titlesById;
    focusCenterRef.current = focusCenterKey;
    selectedKeyRef.current = focusCenterKey;
    const focusing = focusCenterKey !== null;
    // Node size units per layout unit, for the camera at rest; sizes and
    // the layout scale alike with the zoom.
    const rest = restCamera(sigma);
    const restOrigin = sigma.graphToViewport(
      { x: 0, y: 0 },
      { cameraState: rest },
    );
    const restAlong = sigma.graphToViewport(
      { x: 1000, y: 0 },
      { cameraState: rest },
    );
    const sizePerUnit =
      Math.abs(restAlong.x - restOrigin.x) / 1000 / sigma.scaleSize(1, 1);
    const mutedEdge = readCssColor(
      sigma.getContainer(),
      "--scry-muted2",
      "#7a8499",
    );

    // Where each drawn node is now, so it can glide from there.
    const current = new Map<string, LayoutPoint>();
    const currentViewport = new Map<string, LayoutPoint>();
    const currentRadii = new Map<string, number>();
    const incoming = new Set(displayed.nodes.map((node) => node.subjectKey));
    graph.forEachNode((key, attributes) => {
      current.set(key, { x: attributes.x, y: attributes.y });
      if (focusing && incoming.has(key)) {
        currentViewport.set(key, sigma.graphToViewport(attributes));
        currentRadii.set(
          key,
          sigma.scaleSize(
            sigma.getNodeDisplayData(key)?.size ?? attributes.size,
          ),
        );
      }
    });
    // Detach during replacement: Sigma re-indexes the whole remaining graph
    // synchronously for every nodeDropped event, even with scheduled rendering.
    // Keep this store's identity for the renderer's event handlers.
    hoverFocusRef.current = null;
    hoveredEdgeRef.current = null;
    hoverIntentRef.current?.cancel();
    viewportNodesRef.current = new Set();
    viewportRelationsRef.current.clear();
    relationHitsRef.current = [];
    sigma.setGraph(
      new Graph<NodeAttributes>({
        type: "undirected",
        multi: false,
      }),
    );
    graph.clear();
    if (tweenFrameRef.current !== null) {
      window.cancelAnimationFrame(tweenFrameRef.current);
      tweenFrameRef.current = null;
    }

    let targets: Map<string, LayoutPoint>;
    // Node sizes are in graph units; a focused view sizes its nodes in
    // screen pixels through this.
    let focusPixelsPerUnit = 1;
    // Focused-view posters grow into the room the rings leave; the centre
    // grows with the canvas alone, so it keeps its size while the rings load.
    let focusPosterScale = 1;
    let focusCenterScale = 1;
    if (focusCenterKey !== null) {
      // The rings share the overview's frame, so nodes glide in one space.
      // They are sized in screen pixels for the camera at rest on the
      // origin, leaving room beside the outer ring for labels. The frame is
      // pinned first: left to itself it would fit whatever the nodes cover
      // now, and change scale under the rings once they move.
      const extent = extentRef.current;
      sigma.setCustomBBox({ x: [-extent, extent], y: [-extent, extent] });
      const rest = restCamera(sigma);
      // Rebase the existing screen positions into the resting frame before
      // moving nodes. A camera zoom running beside the glide would magnify
      // the destination's pixel-sized posters before shrinking them again.
      for (const [key, point] of currentViewport)
        current.set(key, sigma.viewportToGraph(point, { cameraState: rest }));
      sigma.getCamera().cancelAnimation();
      sigma.getCamera().setState(rest);
      const unit = 1000;
      const origin = sigma.graphToViewport(
        { x: 0, y: 0 },
        { cameraState: rest },
      );
      const along = sigma.graphToViewport(
        { x: unit, y: 0 },
        { cameraState: rest },
      );
      const pixelsPerUnit = Math.max(1e-6, Math.abs(along.x - origin.x) / unit);
      focusPixelsPerUnit = pixelsPerUnit;
      const { width, height } = sigma.getDimensions();
      const outerPixels = Math.max(
        FOCUS_MIN_OUTER_RADIUS_PX,
        Math.min(
          // A narrow canvas gives up label room before ring room; labels
          // that do not fit are left off.
          Math.max(width / 2 - FOCUS_LABEL_ROOM_PX, (width / 2) * 0.8),
          (height / 2) * FOCUS_OUTER_RADIUS_SHARE,
        ),
      );
      targets = egoLayout(
        focusCenterKey,
        focusRings.map((ring) => ring.map((section) => section.keys)),
        outerPixels / pixelsPerUnit,
        FOCUS_RING_SPACING_PX / pixelsPerUnit,
      );
      focusCenterScale = Math.min(
        FOCUS_POSTER_MAX_SCALE,
        Math.max(1, Math.min(width, height) / FOCUS_BASE_CANVAS_PX),
      );
      focusPosterScale = focusPosterScaleFor(
        targets,
        focusCenterKey,
        pixelsPerUnit,
      );
    } else if (overviewLayout) {
      targets = new Map(
        displayed.nodes.map((node) => [
          node.subjectKey,
          overviewLayout.positions.get(node.subjectKey)!,
        ]),
      );
      extentRef.current = overviewLayout.extent;
      sigma.setCustomBBox({
        x: [-overviewLayout.extent, overviewLayout.extent],
        y: [-overviewLayout.extent, overviewLayout.extent],
      });
    } else {
      targets = new Map();
    }
    // The centre always lands at the centre size, growing from wherever it
    // is drawn now, so a layout that runs again mid-glide does not keep a
    // size it was passing through.
    const centerSize =
      (FOCUS_CENTER_RADIUS_PX * focusCenterScale) / focusPixelsPerUnit;
    // A node new to the drawing starts where it goes, or in a focused view
    // at the focused node, so its neighbours fan out from it.
    const fanFrom =
      focusCenterKey !== null
        ? (current.get(focusCenterKey) ?? targets.get(focusCenterKey))
        : undefined;
    const from = new Map<string, LayoutPoint>();
    const fromSizes = new Map<string, number>();
    const targetSizes = new Map<string, number>();
    for (const [key, target] of targets) {
      from.set(key, current.get(key) ?? fanFrom ?? target);
    }

    const zoomOrigin = sigma.graphToViewport({ x: 0, y: 0 });
    const zoomAlong = sigma.graphToViewport({ x: 34, y: 0 });
    const zoomSpacing = Math.hypot(
      zoomAlong.x - zoomOrigin.x,
      zoomAlong.y - zoomOrigin.y,
    );
    // Only a library large enough to fold its neighbourhoods crossfades
    // between them and its titles; a smaller one always shows every title.
    const initialDetailOpacity =
      collapsing && !focusing ? graphDetailOpacity(zoomSpacing) : 1;
    // Preserve the overview boundary on the very first materialized frame,
    // before the camera effect runs its next coalesced update.
    transitionBlobsRef.current =
      focusing || !collapsing
        ? []
        : graphTransitionBlobs(
            groupsRef.current,
            overviewLayout,
            new Set(
              displayed.nodes
                .filter((node) => node.collapsedClusterId === undefined)
                .map((node) => node.clusterId),
            ),
            zoomSpacing,
            sigma.scaleSize(1),
          );
    // Selection decorates each node as it is built, so attaching the graph
    // is the one pass over it.
    const accent = readCssColor(
      sigma.getContainer(),
      "--scry-accent",
      "#5b64ff",
    );
    const selectedTitle = selectedTitleIdRef.current;
    const selectedKey = selectedKeyRef.current;
    const ghosts = new Set<string>();
    for (const node of displayed.nodes) {
      if (node.ghost) ghosts.add(node.subjectKey);
      const position = from.get(node.subjectKey) ?? { x: 0, y: 0 };
      const color = clusterColor(node.clusterId, clusterOrder);
      let attributes: NodeAttributes;
      if (node.collapsedClusterId !== undefined) {
        const size = 24 * Math.sqrt(node.memberCount ?? 1);
        attributes = {
          ...position,
          size: !focusing
            ? (size * (zoomSpacing / 34)) / sigma.scaleSize(1)
            : size,
          color,
          baseSize: size,
          baseColor: color,
          label: nodeLabel(node),
          collapsedClusterId: node.collapsedClusterId,
          hull: overviewLayout?.hulls.get(node.collapsedClusterId),
          dots: overviewLayout?.dots.get(node.collapsedClusterId),
          clusterId: node.clusterId,
        };
      } else if (node.ghost) {
        const item = ghostItems.get(node.subjectKey);
        const ghostColor = withAlpha(color, 0.35);
        const size =
          node.subjectKey === centerKey
            ? centerSize
            : focusing
              ? (FOCUS_GHOST_RADIUS_PX * focusPosterScale) / focusPixelsPerUnit
              : TITLE_NODE_SIZE;
        attributes = {
          ...position,
          size,
          color: ghostColor,
          baseSize: size,
          baseColor: ghostColor,
          label: nodeLabel(node),
          posterUrl: selectPosterVariantUrl(item?.posterUrl, "w70") ?? null,
          clusterId: node.clusterId,
          ghost: true,
        };
      } else {
        const title = join.titleBySubjectKey.get(node.subjectKey);
        const size =
          node.subjectKey === centerKey
            ? centerSize
            : focusing
              ? (FOCUS_NEIGHBOR_RADIUS_PX * focusPosterScale) /
                focusPixelsPerUnit
              : TITLE_NODE_SIZE;
        attributes = {
          ...position,
          size,
          color,
          baseSize: size,
          baseColor: color,
          label: nodeLabel(node),
          titleId: title?.id,
          posterUrl: selectPosterVariantUrl(title?.posterUrl, "w70") ?? null,
          clusterId: node.clusterId,
        };
      }
      if (attributes.collapsedClusterId === undefined && !focusing) {
        if (collapsing)
          attributes.size =
            graphDetailPosterSize(attributes.baseSize, zoomSpacing) /
            sigma.scaleSize(1);
        else if (Number.isFinite(sizePerUnit) && sizePerUnit > 0)
          attributes.size = SPACIOUS_POSTER_HALF_HEIGHT * sizePerUnit;
      }
      // Selection decorates the prepared geometry, not the rating metric.
      // Restoring baseSize here would undo the calibrated poster scale.
      const previousRadius = currentRadii.get(node.subjectKey);
      if (focusing && previousRadius !== undefined) {
        targetSizes.set(node.subjectKey, attributes.size);
        const startSize =
          previousRadius /
          sigma.scaleSize(1) /
          (node.subjectKey === previousCenterKey ? 1.35 : 1);
        fromSizes.set(node.subjectKey, startSize);
        attributes.size = startSize;
      }
      attributes.unselectedSize = attributes.size;
      attributes.unselectedColor = attributes.color;
      const isSelected =
        selectedKey !== null
          ? node.subjectKey === selectedKey
          : attributes.titleId !== undefined &&
            attributes.titleId === selectedTitle;
      if (isSelected) {
        attributes.color = accent;
        attributes.size *= 1.35;
      }
      if (graph.hasNode(node.subjectKey)) {
        graph.replaceNodeAttributes(node.subjectKey, attributes);
      } else {
        graph.addNode(node.subjectKey, attributes);
      }
    }
    // Keep adjacency and edge metadata off the renderer: even hidden WebGL
    // edges run a frame pass on every camera update.
    const style = (link: GraphLink) => {
      const toGhost = ghosts.has(link.from) || ghosts.has(link.to);
      const weight = Math.min(1, Math.max(0, link.weight));
      // In a focused view, links between the neighbours sit behind the
      // focused title's own links.
      const ring =
        focusing && link.from !== focusCenterKey && link.to !== focusCenterKey;
      // The overview draws its links faint and fine at every library size,
      // and faintest between neighbourhoods; the groupings carry the picture.
      const across =
        !focusing &&
        graph.getNodeAttribute(link.from, "clusterId") !==
          graph.getNodeAttribute(link.to, "clusterId");
      // A focused view draws few links, so they can be bolder.
      const alpha = focusing
        ? (0.3 + weight * 0.4) * (toGhost ? 0.7 : 1) * (ring ? 0.55 : 1)
        : (0.035 + weight * 0.09) * (toGhost ? 0.6 : 1) * (across ? 0.45 : 1);
      return {
        size: focusing
          ? (0.4 + weight * 2.2) * (ring ? 0.6 : 1)
          : 0.25 + weight * 0.5,
        color: withAlpha(mutedEdge, alpha),
      };
    };
    linkStoreRef.current = {
      links: new GraphAdjacency(graph.nodes(), displayed.edges),
      style,
    };
    applyDetailOpacity(sigma, detailOpacityRef, initialDetailOpacity);
    sigma.setGraph(graph);
    overviewTitlePxRef.current =
      collapsing && !focusing
        ? overviewTypicalTitlePx(sigma, TITLE_NODE_SIZE)
        : null;
    applyZoomLimits(sigma, graph, overviewTitlePxRef.current);

    const moving = Array.from(targets).some(([key, target]) => {
      const start = from.get(key);
      return (
        (start !== undefined &&
          (start.x !== target.x || start.y !== target.y)) ||
        fromSizes.get(key) !== targetSizes.get(key)
      );
    });
    if (moving) {
      let started: number | null = null;
      const glide = (now: number) => {
        tweenFrameRef.current = null;
        started ??= now;
        const progress = Math.min(1, (now - started) / FOCUS_TWEEN_MS);
        if (afterimageRef.current)
          afterimageRef.current.alpha =
            1 -
            easeOutCubic(Math.min(1, progress / afterimageRef.current.span));
        glideLabelAlphaRef.current = Math.min(
          1,
          Math.max(0, (progress - 0.6) / 0.4),
        );
        const positions = tweenPositions(from, targets, progress);
        graph.updateEachNodeAttributes(
          (key, attributes) => {
            const point = positions.get(key);
            if (point) {
              attributes.x = point.x;
              attributes.y = point.y;
            }
            const startSize = fromSizes.get(key);
            const targetSize = targetSizes.get(key);
            if (startSize !== undefined && targetSize !== undefined) {
              attributes.unselectedSize =
                startSize + (targetSize - startSize) * easeOutCubic(progress);
              attributes.size =
                attributes.unselectedSize * (key === centerKey ? 1.35 : 1);
            }
            return attributes;
          },
          fromSizes.size
            ? { attributes: ["x", "y", "size", "unselectedSize"] }
            : POSITION_HINTS,
        );
        if (progress < 1) {
          tweenFrameRef.current = window.requestAnimationFrame(glide);
        } else {
          afterimageRef.current = null;
          zonesHiddenRef.current = false;
          sigma.scheduleRender();
          flushPendingSelect();
        }
      };
      zonesHiddenRef.current = true;
      glideLabelAlphaRef.current = 0;
      tweenFrameRef.current = window.requestAnimationFrame(glide);
    } else {
      glideLabelAlphaRef.current = 1;
      afterimageRef.current = null;
      zonesHiddenRef.current = false;
      flushPendingSelect();
    }
    // Entering, moving or leaving focus brings the camera back to rest on
    // the frame, where the rings fit; so does any new ring layout, since
    // the rings are sized for the camera at rest.
    if (cameraCenterRef.current !== focusCenterKey || focusCenterKey !== null) {
      cameraCenterRef.current = focusCenterKey;
      fitWhenSettledRef.current = focusCenterKey === null;
      if (!focusing)
        void sigma
          .getCamera()
          .animate(restCamera(sigma), { duration: FOCUS_TWEEN_MS });
    }
    if (focusCenterKey === null && fitWhenSettledRef.current) {
      fitWhenSettledRef.current = false;
      sigma.getCamera().cancelAnimation();
      // A library that folds opens on its whole frame; a smaller one opens
      // framed on its titles, close enough to show their posters.
      const camera = collapsing
        ? null
        : framingCamera(
            sigma,
            graph,
            (attributes) => attributes.collapsedClusterId === undefined,
            SPACIOUS_FIT_PADDING,
            legendRef.current,
          );
      sigma
        .getCamera()
        .setState(camera ? { ...camera, angle: 0 } : restCamera(sigma));
    }
  }, [
    clusterOrder,
    collapsing,
    displayed,
    flushPendingSelect,
    soloKey,
    drawOverlay,
    focusCenterKey,
    focusFrameVersion,
    focusRings,
    join,
    overviewLayout,
    nodeLabel,
    titlesById,
    ghostItems,
  ]);

  React.useEffect(() => {
    expandedClusterIdsRef.current = expandedClusterIds;
  }, [expandedClusterIds]);

  // Only nearby neighbourhoods unfold. Camera events are coalesced so a
  // trackpad gesture makes at most one detail decision per animation frame.
  React.useEffect(() => {
    const sigma = sigmaRef.current;
    if (
      !sigma ||
      !join ||
      join.graph.nodes.length <= LIBRARY_GRAPH_COLLAPSE_THRESHOLD ||
      focusCenterKey !== null
    )
      return;
    let frame: number | null = null;
    let lastSeenFrom = "";
    // The neighbourhoods whose titles are drawn.
    const unfolded = new Set<number>();
    for (const node of displayed?.nodes ?? [])
      if (node.collapsedClusterId === undefined) unfolded.add(node.clusterId);
    let lastDetailOpacity: number | null = null;
    const update = () => {
      frame = null;
      if (fitWhenSettledRef.current) return;
      if (!overviewLayout) return;
      const origin = sigma.graphToViewport({ x: 0, y: 0 });
      const along = sigma.graphToViewport({ x: 34, y: 0 });
      const spacing = Math.hypot(along.x - origin.x, along.y - origin.y);
      const seenFrom = `${origin.x},${origin.y},${along.x},${along.y}`;
      if (seenFrom === lastSeenFrom) return;
      lastSeenFrom = seenFrom;
      const detailOpacity = graphDetailOpacity(spacing);
      const opacityChanged = detailOpacity !== lastDetailOpacity;
      lastDetailOpacity = detailOpacity;
      // A glide the sync effect started (leaving a focused view, say) is
      // left to finish: it moves nodes in graph space, so a camera change
      // does not disturb it, and its last frame flushes the pending
      // selection. The first projection after subscribing always differs,
      // so cancelling here froze every such glide on its first frame.
      if (opacityChanged) {
        transitionBlobsRef.current = graphTransitionBlobs(
          groupsRef.current,
          overviewLayout,
          unfolded,
          spacing,
          sigma.scaleSize(1),
        );
        // The titles fade as one layer; their colours stay as they are.
        applyDetailOpacity(sigma, detailOpacityRef, detailOpacity);
        sigma.scheduleRender();
      }
      const { width, height } = sigma.getDimensions();
      const projection = viewportProjection(sigma);
      const regions = overviewLayout.regions.map((region) => {
        const corners = [
          projectGraphPoint(projection, region.left, region.top),
          projectGraphPoint(projection, region.right, region.top),
          projectGraphPoint(projection, region.left, region.bottom),
          projectGraphPoint(projection, region.right, region.bottom),
        ];
        return {
          id: region.id,
          left: Math.min(...corners.map((p) => p.x)),
          right: Math.max(...corners.map((p) => p.x)),
          top: Math.min(...corners.map((p) => p.y)),
          bottom: Math.max(...corners.map((p) => p.y)),
        };
      });
      // Most frames change nothing, and must not reach React.
      const known = expandedClusterIdsRef.current;
      if (graphDetailClusters(known, regions, spacing, width, height) !== known)
        setExpandedClusterIds((previous) =>
          graphDetailClusters(previous, regions, spacing, width, height),
        );
    };
    const schedule = () => {
      if (frame === null) frame = window.requestAnimationFrame(update);
    };
    const camera = sigma.getCamera();
    camera.on("updated", schedule);
    sigma.on("afterRender", schedule);
    schedule();
    return () => {
      camera.off("updated", schedule);
      sigma.off("afterRender", schedule);
      if (frame !== null) window.cancelAnimationFrame(frame);
    };
  }, [focusCenterKey, join, overviewLayout, displayed]);

  const keyboardNodesRef = React.useRef(keyboardNodes);
  React.useEffect(() => {
    keyboardNodesRef.current = keyboardNodes;
  }, [keyboardNodes]);
  const focusGroup = React.useCallback((clusterId: number) => {
    const sigma = sigmaRef.current;
    const graph = graphRef.current;
    if (!sigma || !graph) {
      return;
    }
    // The arrow keys then cycle through this cluster.
    setFocusedKey(firstNodeInCluster(keyboardNodesRef.current, clusterId));
    const camera = framingCamera(
      sigma,
      graph,
      (attributes) => attributes.clusterId === clusterId,
      1.5,
      legendRef.current,
    );
    if (camera) {
      void sigma.getCamera().animate(camera, { duration: 400 });
    }
  }, []);

  const selectNeighborhood = React.useCallback(
    (clusterId: number) => {
      const next = toggleClusterExpanded(selectedNeighborhoods, clusterId);
      setSelectedNeighborhoods(next);
      const sigma = sigmaRef.current;
      const graph = graphRef.current;
      if (!sigma || !graph) return;
      const layout = largeLayoutRef.current;
      if (!layout) {
        const camera = framingCamera(
          sigma,
          graph,
          (attributes) => next.size === 0 || next.has(attributes.clusterId),
          1.5,
          legendRef.current,
        );
        if (camera) void sigma.getCamera().animate(camera, { duration: 300 });
        return;
      }
      // Fit the complete selected clouds, even when the renderer currently
      // holds only their collapsed center nodes. Unplaced titles are excluded
      // from a named selection but included when clearing the selection.
      const bounds = graphNeighborhoodBounds(layout.regions, next);
      if (!bounds) return;
      const corners = [
        { x: bounds.left, y: bounds.top },
        { x: bounds.right, y: bounds.top },
        { x: bounds.right, y: bounds.bottom },
        { x: bounds.left, y: bounds.bottom },
      ].map((point) => sigma.graphToViewport(point));
      const { width, height } = sigma.getDimensions();
      if (width <= 0 || height <= 0) return;
      const center = sigma.graphToFramedGraph({
        x: (bounds.left + bounds.right) / 2,
        y: (bounds.top + bounds.bottom) / 2,
      });
      const ratio =
        sigma.getCamera().getState().ratio *
        OVERVIEW_FIT_PADDING *
        Math.max(
          (Math.max(...corners.map((p) => p.x)) -
            Math.min(...corners.map((p) => p.x))) /
            width,
          (Math.max(...corners.map((p) => p.y)) -
            Math.min(...corners.map((p) => p.y))) /
            height,
        );
      void sigma.getCamera().animate({ ...center, ratio }, { duration: 300 });
    },
    [selectedNeighborhoods],
  );

  // A focused view rests on its rings; the overview fits its titles, which
  // the layout gathers well inside the frame around the cluster ring.
  const resetCamera = React.useCallback(() => {
    const sigma = sigmaRef.current;
    const graph = graphRef.current;
    if (!sigma) {
      return;
    }
    const camera =
      focusCenterRef.current === null && graph
        ? framingCamera(
            sigma,
            graph,
            () => true,
            collapsingRef.current ? OVERVIEW_FIT_PADDING : SPACIOUS_FIT_PADDING,
            legendRef.current,
          )
        : null;
    void sigma
      .getCamera()
      .animate(camera ?? restCamera(sigma), { duration: 300 });
  }, []);

  React.useImperativeHandle(controlsRef, () => ({ fit: resetCamera }), [
    resetCamera,
  ]);

  // The node picked in the graph, while it is still drawn.
  const displayedNodesByKey = React.useMemo(
    () =>
      new Map((displayed?.nodes ?? []).map((node) => [node.subjectKey, node])),
    [displayed],
  );
  const selectedNode =
    selectedKey !== null
      ? (displayedNodesByKey.get(selectedKey) ?? null)
      : null;
  const shownFocusedKey =
    focusedKey !== null && displayedNodesByKey.has(focusedKey)
      ? focusedKey
      : null;

  React.useEffect(() => {
    selectedKeyRef.current = selectedNode?.subjectKey ?? null;
    applySelection();
    sigmaRef.current?.refresh();
  }, [applySelection, selectedNode]);
  React.useEffect(() => {
    focusedKeyRef.current = shownFocusedKey;
    sigmaRef.current?.scheduleRender();
  }, [shownFocusedKey]);

  // What a node's neighbours are asked for by: an owned node's graph target
  // key in the graph's facet, or an explored title's first key in the
  // discovery vocabulary in its own facet.
  const neighborAnchor = React.useCallback(
    (node: GraphNode): { targetKey: string; facet: Facet } | null => {
      if (node.collapsedClusterId !== undefined) {
        return null;
      }
      const item = node.ghost
        ? traversal.ghostItems.get(node.subjectKey)
        : undefined;
      if (item) {
        const targetKey = neighborTargetKey(item);
        return targetKey
          ? { targetKey, facet: discoveryItemFacet(item) ?? facet }
          : null;
      }
      const targetKey = node.targetKey.trim();
      return targetKey ? { targetKey, facet } : null;
    },
    [facet, traversal.ghostItems],
  );

  // Labels of expanded nodes as they read when expanded, so the trail can
  // still name an anchor that a filter has since hidden.
  const [anchorLabels, setAnchorLabels] = React.useState<
    ReadonlyMap<string, string>
  >(() => new Map());

  const expandNode = React.useCallback(
    async (node: GraphNode) => {
      const key = node.subjectKey;
      const anchor = neighborAnchor(node);
      if (!anchor) {
        return;
      }
      const label = nodeLabel(node);
      const anchorTags = node.ghost
        ? traversal.ghostItems.get(key)?.canonicalTags
        : join?.titleBySubjectKey.get(key)?.canonicalTags;
      const token = beginExpansion(expandTokenRef);
      setExpandingKey(key);
      setExpandNotice(null);
      try {
        const cacheKey = `${anchor.facet}|${anchor.targetKey}`;
        let neighbors = neighborCacheRef.current.get(cacheKey);
        if (!neighbors) {
          const { data, error } = await client
            .query<NeighborsData>(
              discoveryNeighborsQuery,
              { input: { ...anchor, limit: NEIGHBOR_LIMIT } },
              // A title added or requested since an earlier read must not
              // come back from the cache as still addable.
              { requestPolicy: "network-only" },
            )
            .toPromise();
          if (error) {
            throw error;
          }
          neighbors = {
            items: data?.discoveryNeighbors?.items ?? [],
            groups: data?.discoveryNeighbors?.groups ?? [],
          };
          neighborCacheRef.current.set(cacheKey, neighbors);
        }
        const { items, groups } = neighbors;
        if (!isCurrentExpansion(expandTokenRef, token)) {
          return;
        }
        if (items.length === 0) {
          setExpandNotice({ key, kind: "empty" });
          return;
        }
        const found = items;
        setReasonsByPair((current) => {
          const next = new Map(current);
          for (const item of found) {
            const target =
              ownedSubjectForItem(item, ownedIndexRef.current) ??
              ghostSubjectKey(item);
            if (target && target !== key) {
              next.set(
                edgePairKey(key, target),
                neighborReason(anchorTags, item, moreLikeThisEdgeKinds(item)),
              );
            }
          }
          return next;
        });
        setAnchorLabels((current) =>
          current.get(key) === label
            ? current
            : new Map(current).set(key, label),
        );
        setTraversal((current) =>
          expandTraversal(
            current,
            key,
            items,
            ownedIndexRef.current,
            LIBRARY_GRAPH_GHOST_CAP,
            groups,
          ),
        );
      } catch (error) {
        if (isCurrentExpansion(expandTokenRef, token)) {
          setGlobalStatus(
            discoveryErrorMessage(error, t, t("status.apiError")),
            { level: "ERROR" },
          );
        }
      } finally {
        if (isCurrentExpansion(expandTokenRef, token)) {
          setExpandingKey(null);
        }
      }
    },
    [
      client,
      join,
      neighborAnchor,
      nodeLabel,
      setGlobalStatus,
      t,
      traversal.ghostItems,
    ],
  );

  const [historyExpansion, setHistoryExpansion] = React.useState<string | null>(
    null,
  );
  const historySnapshot = React.useMemo(
    () => ({
      traversal,
      reasonsByPair,
      selectedKey,
      focusedKey,
      selectionCardOpen,
      expandingKey,
    }),
    [
      traversal,
      reasonsByPair,
      selectedKey,
      focusedKey,
      selectionCardOpen,
      expandingKey,
    ],
  );
  const restoreHistory = React.useCallback((saved: typeof historySnapshot) => {
    invalidateExpansions(expandTokenRef);
    const pending = pendingSelectRef.current;
    if (pending) window.clearTimeout(pending.timer);
    pendingSelectRef.current = null;
    setTraversal(saved.traversal);
    setReasonsByPair(saved.reasonsByPair);
    setSelectedKey(saved.selectedKey);
    setFocusedKey(saved.focusedKey);
    setSelectionCardOpen(saved.selectionCardOpen);
    setExpandingKey(null);
    setExpandNotice(null);
    setHistoryExpansion(saved.expandingKey);
  }, []);
  const pushGraphHistory = useLibraryGraphHistory(
    sourceKey,
    historySnapshot,
    restoreHistory,
  );
  React.useEffect(() => {
    if (!historyExpansion) return;
    const node = exploredNodesByKey.get(historyExpansion);
    if (!node) return;
    setHistoryExpansion(null);
    void expandNode(node);
  }, [historyExpansion, exploredNodesByKey, expandNode]);

  // Leaves the focused view for the library overview, dropping what was
  // explored from it.
  const exitFocus = React.useCallback(() => {
    if (selectedKey !== null) pushGraphHistory();
    setHistoryExpansion(null);
    invalidateExpansions(expandTokenRef);
    setTraversal(emptyTraversal<DiscoveryItem>());
    setReasonsByPair(new Map());
    setSelectedKey(null);
    setFocusedKey(null);
    setExpandingKey(null);
    setExpandNotice(null);
  }, [pushGraphHistory, selectedKey]);

  // Picking a node focuses the view on it and brings in more like it. The
  // trail follows the focus: a node already on it cuts the trail back to it,
  // and any other node is explored from.
  const activateNode = React.useCallback(
    (key: string, openTitle: boolean) => {
      const graph = graphRef.current;
      if (!graph || !graph.hasNode(key)) {
        return;
      }
      const attributes = graph.getNodeAttributes(key);
      if (attributes.collapsedClusterId !== undefined) {
        const clusterId = attributes.collapsedClusterId;
        const sigma = sigmaRef.current;
        if (largeLayout && sigma) {
          const point = { x: attributes.x, y: attributes.y };
          const origin = sigma.graphToViewport(point);
          const step = sigma.graphToViewport({ x: point.x + 34, y: point.y });
          const spacing = Math.hypot(step.x - origin.x, step.y - origin.y);
          const center = sigma.graphToFramedGraph(point);
          sigma.getCamera().setState({
            x: center.x,
            y: center.y,
            ratio: (sigma.getCamera().getState().ratio * spacing) / 50,
          });
          return;
        }
        setExpandedClusterIds((current) =>
          toggleClusterExpanded(current, clusterId),
        );
        return;
      }
      invalidateExpansions(expandTokenRef);
      setExpandingKey(null);
      setExpandNotice(null);
      if (selectedKey !== key) pushGraphHistory();
      setHistoryExpansion(null);
      setSelectedKey(key);
      setSelectionCardOpen(true);
      setFocusedKey(key);
      const title = attributes.titleId
        ? titlesByIdRef.current.get(attributes.titleId)
        : undefined;
      const previous = pendingSelectRef.current;
      if (previous) {
        window.clearTimeout(previous.timer);
        pendingSelectRef.current = null;
      }
      if (title && openTitle) {
        // Opened when the glide lands; the timer covers a glide that never
        // starts or is cut short.
        pendingSelectRef.current = {
          title,
          timer: window.setTimeout(
            flushPendingSelect,
            FOCUS_TWEEN_MS + SELECT_AFTER_GLIDE_SLACK_MS,
          ),
        };
      }
      const position = traversal.expansions.findIndex(
        (expansion) => expansion.anchor === key,
      );
      if (position >= 0) {
        setTraversal((current) => collapseTraversalToCrumb(current, position));
        return;
      }
      const node = exploredNodesByKey.get(key);
      if (node) {
        void expandNode(node);
      }
    },
    [
      expandNode,
      exploredNodesByKey,
      flushPendingSelect,
      traversal.expansions,
      largeLayout,
      selectedKey,
      pushGraphHistory,
    ],
  );
  React.useEffect(() => {
    activateNodeRef.current = activateNode;
  }, [activateNode]);

  const actedGhostKeyRef = React.useRef<string | null>(null);
  const onCatalogChangedRef = React.useRef(onCatalogChanged);
  React.useEffect(() => {
    onCatalogChangedRef.current = onCatalogChanged;
  }, [onCatalogChanged]);
  React.useEffect(() => {
    catalogChangedRef.current = ({ addedTitleId }) => {
      const acted = actedGhostKeyRef.current;
      if (acted && addedTitleId) {
        setTraversal((current) =>
          stampGhostTitle(current, acted, addedTitleId),
        );
      }
      // Replies read before the change may offer the title as addable.
      neighborCacheRef.current.clear();
      // The listing catches up in the background; the dialog does not wait.
      void onCatalogChangedRef.current?.();
    };
  }, []);

  // A crumb focuses its node again, cutting the trail back to it.
  const collapseToCrumb = React.useCallback(
    (index: number) => {
      const anchor = traversal.expansions[index]?.anchor;
      if (!anchor) {
        exitFocus();
        return;
      }
      invalidateExpansions(expandTokenRef);
      setExpandingKey(null);
      setExpandNotice(null);
      if (selectedKey !== anchor) pushGraphHistory();
      setHistoryExpansion(null);
      setTraversal((current) => collapseTraversalToCrumb(current, index));
      setSelectedKey(anchor);
      setSelectionCardOpen(true);
      setFocusedKey(anchor);
    },
    [exitFocus, traversal.expansions, selectedKey, pushGraphHistory],
  );

  const handleCanvasKeyDown = React.useCallback(
    (event: React.KeyboardEvent<HTMLDivElement>) => {
      switch (event.key) {
        case "ArrowRight":
        case "ArrowDown":
        case "ArrowLeft":
        case "ArrowUp": {
          event.preventDefault();
          const step =
            event.key === "ArrowRight" || event.key === "ArrowDown" ? 1 : -1;
          setFocusedKey(
            nextNodeInCluster(
              keyboardNodes,
              shownFocusedKey ?? selectedNode?.subjectKey ?? null,
              shownFocusedKey ? step : 0,
            ),
          );
          return;
        }
        case "Enter":
        case " ": {
          if (shownFocusedKey) {
            event.preventDefault();
            activateNode(shownFocusedKey, event.ctrlKey || event.metaKey);
          }
          return;
        }
        case "Escape": {
          // An open title panel takes Escape first; the page closes it.
          if (selectedTitleId !== null) {
            return;
          }
          if (selectedNode) {
            event.preventDefault();
            if (selectionCardOpen) {
              setSelectionCardOpen(false);
            } else {
              exitFocus();
            }
          } else if (shownFocusedKey) {
            event.preventDefault();
            setFocusedKey(null);
          }
          return;
        }
        default:
          return;
      }
    },
    [
      activateNode,
      exitFocus,
      keyboardNodes,
      selectedNode,
      selectionCardOpen,
      selectedTitleId,
      shownFocusedKey,
    ],
  );

  // A hovered node or edge that a filter removed has no tooltip.
  const displayedKeys = React.useMemo(
    () => new Set(displayed?.nodes.map((node) => node.subjectKey) ?? []),
    [displayed],
  );
  const shownHover =
    hover &&
    (hover.kind === "node"
      ? displayedKeys.has(hover.key)
      : displayedKeys.has(hover.from) && displayedKeys.has(hover.to))
      ? hover
      : null;
  // Why a hovered result is a neighbour: from its link, or for a node in a
  // focused view, from its link to the focused node.
  const hoverReasonPair =
    shownHover?.kind === "edge"
      ? edgePairKey(shownHover.from, shownHover.to)
      : shownHover?.kind === "node" &&
          focusCenterKey !== null &&
          shownHover.key !== focusCenterKey
        ? edgePairKey(focusCenterKey, shownHover.key)
        : null;
  const hoverReason =
    hoverReasonPair !== null ? reasonsByPair.get(hoverReasonPair) : undefined;
  const hoverReasonLines = hoverReason
    ? neighborReasonLines(hoverReason, t)
    : [];
  // An edge with no reason falls back to naming its kinds.
  const hoverKindsOnly =
    shownHover?.kind === "edge" && hoverReasonLines.length === 0;
  const hoverTitle = shownHover?.kind === "node" ? shownHover.lines : [];
  const hoverLines = hoverKindsOnly
    ? libraryGraphEdgeKindLabels(shownHover.lines, t)
    : hoverReasonLines;
  const visibleNodeCount = join?.graph.nodes.length ?? 0;
  const selectedVisible =
    selectedTitleId !== null && titlesById.has(selectedTitleId);
  // Titles still paging, or the graph still loading for them, show as
  // loading; a finished listing with nothing to draw shows as empty.
  const graphStatus: "loading" | "empty" | "notBuilt" | "failed" | "ready" =
    loadStatus === "failed"
      ? "failed"
      : loadStatus === "notBuilt"
        ? "notBuilt"
        : loadStatus === "pending" ||
            !join ||
            join !== incomingJoin ||
            paintedJoin !== join
          ? "loading"
          : visibleNodeCount === 0
            ? "empty"
            : "ready";
  // Once a graph is drawn, reloads (a library scan refetching titles, say)
  // keep it on screen; only one that lasts gets the small corner indicator.
  const loadingShown = graphStatus === "loading" || previewing;
  const refreshing = loadingShown && paintedJoin !== null;
  const graphDrawn = graphStatus === "ready" || refreshing;
  React.useEffect(() => {
    onDrawnChange?.(graphDrawn);
    return () => onDrawnChange?.(false);
  }, [graphDrawn, onDrawnChange]);
  const [refreshIndicatorDue, setRefreshIndicatorDue] = React.useState(false);
  React.useEffect(() => {
    if (!refreshing) return;
    const timer = window.setTimeout(
      () => setRefreshIndicatorDue(true),
      REFRESH_INDICATOR_DELAY_MS,
    );
    return () => {
      window.clearTimeout(timer);
      setRefreshIndicatorDue(false);
    };
  }, [refreshing]);

  const crumbs = React.useMemo(
    () =>
      traversal.expansions.map((expansion) => ({
        anchor: expansion.anchor,
        label: anchorLabels.get(expansion.anchor) ?? expansion.anchor,
      })),
    [anchorLabels, traversal.expansions],
  );
  const selectedItem =
    selectedNode?.ghost === true
      ? (traversal.ghostItems.get(selectedNode.subjectKey) ?? null)
      : null;
  const { canAddItem, canRequestItem, onAction, onOpenResolved } =
    moreLikeThisActions.stripProps;
  // Owned nodes and discovered catalog matches open their overview instead
  // of offering Add or Request.
  const pickedCatalogTitle = graphSelectionCatalogTitle(
    selectedNode
      ? join?.titleBySubjectKey.get(selectedNode.subjectKey)
      : undefined,
    selectedItem,
    catalogIndex,
    titles ?? [],
  );
  // The graph keeps its listing through backdrop-only refetches; the card
  // and the overview it opens show the title as it is now.
  const selectedCatalogTitle = pickedCatalogTitle
    ? (currentTitlesById.get(pickedCatalogTitle.id) ?? pickedCatalogTitle)
    : null;
  const selectedResolved =
    selectedCatalogTitle !== null ||
    (selectedItem !== null && isLibraryItem(selectedItem, catalogIndex));
  const openSelected = selectedCatalogTitle
    ? () => onOpenOverview(selectedCatalogTitle)
    : selectedItem?.resolvedTitleId?.trim() && onOpenResolved
      ? () => void onOpenResolved(selectedItem)
      : null;
  const selectedAddable =
    selectedItem !== null &&
    !selectedResolved &&
    !selectedItem.ownedInInput &&
    (canAddItem?.(selectedItem) ?? false);
  const selectedRequestable =
    selectedItem !== null &&
    !selectedResolved &&
    !selectedItem.ownedInInput &&
    !selectedAddable &&
    (canRequestItem?.(selectedItem) ?? false);
  const focusedNode = shownFocusedKey
    ? (displayedNodesByKey.get(shownFocusedKey) ?? null)
    : null;
  const focusedItem = focusedNode?.ghost
    ? (traversal.ghostItems.get(focusedNode.subjectKey) ?? null)
    : null;
  const focusedLabel = focusedNode
    ? focusedItem && !isLibraryItem(focusedItem, catalogIndex)
      ? t("libraryGraph.focusedOutsideLibrary", {
          title: nodeLabel(focusedNode),
        })
      : nodeLabel(focusedNode)
    : "";

  return (
    <section
      aria-label={t("libraryGraph.regionLabel")}
      aria-controls={selectedVisible ? contextPanelId : undefined}
      className="flex h-full min-h-[24rem] flex-col gap-3"
    >
      {focusCenterKey !== null ? (
        <nav
          aria-label={t("libraryGraph.trailLabel")}
          className="flex flex-wrap items-center gap-1.5"
          data-testid="library-graph-trail"
        >
          {crumbs.map((crumb, index) =>
            crumbs.length > 4 &&
            index > 0 &&
            index < crumbs.length - 2 ? null : (
              <React.Fragment key={crumb.anchor}>
                {index > 0 ? (
                  <span
                    aria-hidden="true"
                    className="text-[var(--scry-muted2)]"
                  >
                    ›
                  </span>
                ) : null}
                {crumbs.length > 4 && index === crumbs.length - 2 ? (
                  <>
                    <span
                      aria-hidden="true"
                      className="text-[var(--scry-muted2)]"
                    >
                      …
                    </span>
                    <span
                      aria-hidden="true"
                      className="text-[var(--scry-muted2)]"
                    >
                      ›
                    </span>
                  </>
                ) : null}
                <button
                  type="button"
                  onClick={() => collapseToCrumb(index)}
                  aria-current={
                    index === crumbs.length - 1 ? "step" : undefined
                  }
                  className="max-w-[12rem] truncate rounded-full border border-[var(--scry-border2)] bg-[var(--scry-inset)] px-2.5 py-0.5 text-[12px] text-[var(--scry-body)] transition hover:bg-[var(--scry-hover)] aria-[current=step]:border-[var(--scry-accent)]"
                >
                  {crumb.label}
                </button>
              </React.Fragment>
            ),
          )}
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={exitFocus}
            className="ml-auto h-7 gap-1.5 rounded-[8px] border-[var(--scry-border2)] bg-[var(--scry-inset)] px-2.5 text-[12px] shadow-none"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
            {t("libraryGraph.backToOverview")}
          </Button>
        </nav>
      ) : null}
      <div className="relative min-h-[20rem] flex-1 overflow-hidden rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfD)]">
        <div
          ref={containerRef}
          tabIndex={0}
          role="application"
          aria-label={t("libraryGraph.canvasLabel")}
          onKeyDown={handleCanvasKeyDown}
          className="absolute inset-0 touch-none outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent)] max-sm:bottom-14"
          data-testid="library-graph-canvas"
        />
        <div aria-live="polite" className="sr-only">
          {focusedLabel}
        </div>
        <canvas
          ref={overlayRef}
          aria-hidden="true"
          className="pointer-events-none absolute left-0 top-0"
        />
        {neighborhoodLegend.length > 0 ? (
          <ul
            ref={legendRef}
            aria-label={t(
              focusCenterKey !== null
                ? "libraryGraph.recommendationGroupsLabel"
                : "libraryGraph.clustersLabel",
            )}
            className="absolute left-3 top-3 z-10 flex max-h-[calc(100%-1.5rem)] max-w-[calc(100%-1.5rem)] flex-col gap-1.5 overflow-y-auto overscroll-contain rounded-[10px] max-sm:inset-x-3 max-sm:bottom-3 max-sm:top-auto max-sm:flex-row max-sm:overflow-x-auto max-sm:overflow-y-hidden border border-[var(--scry-border2)] bg-[var(--scry-card2)]/90 p-2 text-[12px] shadow-lg backdrop-blur-sm"
          >
            {neighborhoodLegend.map((band) => (
              <li key={band.key} className="max-sm:shrink-0">
                <button
                  type="button"
                  disabled={focusCenterKey !== null}
                  aria-pressed={
                    focusCenterKey === null
                      ? selectedNeighborhoods.has(Number(band.key))
                      : undefined
                  }
                  onClick={() => selectNeighborhood(Number(band.key))}
                  className="flex w-full min-w-0 items-center gap-2 rounded-[6px] border border-transparent px-2 py-1 text-left text-[var(--scry-ink2)] aria-pressed:border-[var(--scry-accent)] hover:bg-[var(--scry-hover)]"
                  style={{ backgroundColor: withAlpha(band.color, 0.14) }}
                >
                  <span
                    aria-hidden="true"
                    className="h-2 w-2 shrink-0 rounded-full"
                    style={{ backgroundColor: band.color }}
                  />
                  <span className="min-w-0 break-words max-sm:whitespace-nowrap">
                    {band.name}
                  </span>
                  <span className="ml-auto shrink-0 pl-2 tabular-nums text-[var(--scry-muted2)]">
                    {band.count}
                  </span>
                </button>
              </li>
            ))}
          </ul>
        ) : null}
        {groups
          .filter((group) => group.named)
          .map((group) => (
            <button
              key={group.id}
              type="button"
              ref={(element) => {
                if (element) {
                  hullLabelRefs.current.set(group.id, element);
                } else {
                  hullLabelRefs.current.delete(group.id);
                }
              }}
              onClick={() => focusGroup(group.id)}
              style={{ visibility: "hidden" }}
              className="absolute left-0 top-0 max-w-[14rem] truncate rounded-full border-2 bg-[var(--scry-card2)] px-3 py-1 text-[13px] font-bold max-sm:max-w-[9rem] max-sm:px-2 max-sm:py-0.5 max-sm:text-[11px] text-[var(--scry-ink)] shadow-[0_2px_10px_rgba(0,0,0,0.6)]"
            >
              <span
                aria-hidden="true"
                className="mr-1.5 inline-block h-2 w-2 rounded-full align-middle"
                style={{ backgroundColor: group.color }}
              />
              {group.name}
            </button>
          ))}
        {shownHover && hoverTitle.length + hoverLines.length > 0 ? (
          <div
            role="tooltip"
            className="pointer-events-none absolute z-10 max-w-[16rem] rounded-[8px] border border-[var(--scry-border2)] px-2.5 py-1.5 text-[12px] text-[var(--popover-foreground)] shadow-[var(--scry-hover-card-shadow)]"
            style={{
              left: shownHover.x + 12,
              top: shownHover.y + 12,
              // The popover tint over the page colour, as the calendar's
              // hover card does: glass tints are see-through, and lines
              // behind a card would cross its text.
              backgroundColor: "var(--background)",
              backgroundImage:
                "linear-gradient(var(--popover), var(--popover))",
            }}
          >
            {hoverKindsOnly ? (
              <div className="mb-0.5 text-[11px] text-[var(--scry-muted2)]">
                {t("libraryGraph.linkedBy")}
              </div>
            ) : null}
            {hoverTitle.map((line) => (
              <div key={`title:${line}`} className="font-semibold">
                {line}
              </div>
            ))}
            {hoverLines.map((line) => (
              <div
                key={`why:${line}`}
                className={
                  hoverTitle.length > 0 ? "text-[var(--scry-muted2)]" : ""
                }
              >
                {line}
              </div>
            ))}
          </div>
        ) : null}
        {loadingShown && (!refreshing || refreshIndicatorDue) ? (
          <div
            role="status"
            className={
              refreshing
                ? "pointer-events-none absolute right-4 top-4 w-48 rounded-lg bg-[var(--scry-surfD)] p-3 text-[13px] text-[var(--scry-muted2)]"
                : "pointer-events-none absolute inset-0 flex flex-col items-center justify-center gap-3 p-6 text-center text-[13px] text-[var(--scry-muted2)]"
            }
          >
            {t("label.loading")}
            <style>{`@keyframes library-graph-loading { from { transform: translateX(-100%); } to { transform: translateX(340%); } }`}</style>
            <div
              role="progressbar"
              aria-label={t("label.loading")}
              aria-valuemin={0}
              aria-valuemax={100}
              aria-valuenow={
                loadStatus === "pending"
                  ? undefined
                  : incomingJoin && !previewing
                    ? 95
                    : 60 +
                      30 *
                        Math.min(
                          1,
                          Math.max(currentTitles.length, loadedTitles) /
                            Math.max(1, totalTitles),
                        )
              }
              className="h-2 w-full max-w-xs overflow-hidden rounded-full bg-[var(--scry-border2)]"
            >
              <div
                className="h-full rounded-full bg-[var(--scry-accent)] transition-[width] duration-300"
                style={
                  loadStatus === "pending"
                    ? {
                        width: "30%",
                        animation:
                          "library-graph-loading 1.2s ease-in-out infinite",
                      }
                    : {
                        width: `${incomingJoin && !previewing ? 95 : 60 + 30 * Math.min(1, Math.max(currentTitles.length, loadedTitles) / Math.max(1, totalTitles))}%`,
                      }
                }
              />
            </div>
          </div>
        ) : graphStatus === "empty" ||
          graphStatus === "notBuilt" ||
          graphStatus === "failed" ? (
          <div
            className="absolute inset-0 flex items-center justify-center p-6 text-center text-[13px] text-[var(--scry-muted2)]"
            data-testid="library-graph-status"
          >
            {graphStatus === "notBuilt"
              ? t("libraryGraph.notBuilt")
              : graphStatus === "failed"
                ? t("status.apiError")
                : t("libraryGraph.empty")}
            {graphStatus === "failed"
              ? null
              : ` ${t("libraryGraph.builtByDiscoverySync")}`}
          </div>
        ) : null}
        {selectionCardOpen &&
        selectedNode &&
        selectedNode.collapsedClusterId === undefined ? (
          <LibraryGraphSelectionCard
            key={selectedNode.subjectKey}
            label={nodeLabel(selectedNode)}
            item={selectedItem}
            title={selectedCatalogTitle}
            facet={facet}
            ghost={selectedNode.ghost}
            inLibrary={!selectedNode.ghost || selectedResolved}
            onClose={() => {
              setSelectionCardOpen(false);
              containerRef.current?.focus({ preventScroll: true });
            }}
          >
            <div className="flex flex-wrap items-center justify-end gap-1.5">
              {selectedResolved && openSelected ? (
                <Button
                  type="button"
                  size="sm"
                  onClick={() => {
                    setSelectionCardOpen(false);
                    openSelected();
                  }}
                  className="h-11 min-w-24 gap-2 rounded-[10px] px-5 text-sm font-semibold"
                >
                  {t("nav.group.overview")}
                  <ArrowUpRight className="h-4 w-4" aria-hidden="true" />
                </Button>
              ) : null}
              {selectedItem && (selectedAddable || selectedRequestable) ? (
                <Button
                  type="button"
                  size="sm"
                  onClick={() => {
                    actedGhostKeyRef.current = selectedNode.subjectKey;
                    void onAction?.(selectedItem);
                  }}
                  className="h-11 min-w-24 rounded-[10px] px-5 text-sm font-semibold"
                >
                  {selectedAddable
                    ? t("discovery.add")
                    : t("discovery.request")}
                </Button>
              ) : null}
            </div>
            {expandingKey === selectedNode.subjectKey ? (
              <p role="status" className="text-[var(--scry-muted2)]">
                {t("libraryGraph.findingMoreLikeThis")}
              </p>
            ) : null}
            {expandNotice?.key === selectedNode.subjectKey &&
            expandNotice.kind === "empty" ? (
              <p role="status" className="text-[var(--scry-muted2)]">
                {t("libraryGraph.moreLikeThisEmpty")}
              </p>
            ) : null}
          </LibraryGraphSelectionCard>
        ) : null}
      </div>
      {moreLikeThisActions.dialogs}
    </section>
  );
}
