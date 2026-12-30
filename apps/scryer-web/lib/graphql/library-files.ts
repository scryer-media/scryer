import {
  DELETE_PREVIEW_FIELDS,
  DELETE_PREVIEW_MEDIA_FILES_FIELDS,
} from "./queries.ts";

/** The arguments both reads of the Files page take. */
const LIBRARY_MEDIA_FILES_HEAD = `(
  $facet: MediaFacetValue!
  $libraryIds: [ID!]
  $titleId: ID
  $seasonNumber: Int
  $search: String
  $qualityLabels: [String!]
  $releaseGroups: [String!]
  $roles: [MediaFileRoleValue!]
  $unassignedOnly: Boolean!
  $sort: LibraryMediaFileSortValue!
  $direction: SortDirectionValue!
  $limit: Int!
  $offset: Int!
) {
  libraryMediaFilesPage(
    facet: $facet
    libraryIds: $libraryIds
    titleId: $titleId
    seasonNumber: $seasonNumber
    search: $search
    qualityLabels: $qualityLabels
    releaseGroups: $releaseGroups
    roles: $roles
    unassignedOnly: $unassignedOnly
    sort: $sort
    direction: $direction
    limit: $limit
    offset: $offset
  ) {
`;

/** One page of files. Its totals are a separate read, made when the filters change. */
export const libraryMediaFilesPageQuery = `query LibraryMediaFilesPage${LIBRARY_MEDIA_FILES_HEAD}    items {
      id
      titleId
      titleName
      titleYear
      libraryId
      facet
      episodeId
      seasonNumber
      episodeNumber
      episodeTitle
      episodeCount
      role
      filePath
      sizeBytes
      qualityLabel
      releaseGroup
      audioLanguages
      videoCodec
      videoWidth
      videoHeight
      videoHdrFormat
      audioCodec
      audioChannels
      createdAt
    }
  }
}`;

/** The count and size of every file the filters keep, in any order and on any page. */
export const libraryMediaFilesTotalsQuery = `query LibraryMediaFilesTotals${LIBRARY_MEDIA_FILES_HEAD}    totalCount
    totalSizeBytes
  }
}`;

export const libraryMediaFileFilterOptionsQuery = `query LibraryMediaFileFilterOptions($facet: MediaFacetValue!, $libraryIds: [ID!], $titleId: ID) {
  libraryMediaFileFilterOptions(facet: $facet, libraryIds: $libraryIds, titleId: $titleId) {
    qualityLabels
    releaseGroups
  }
}`;

export const libraryFilesTitleQuery = `query LibraryFilesTitle($id: ID!) {
  title(id: $id) {
    id
    libraryId
    name
    year
    collections {
      collectionIndex
    }
  }
}`;

export const deleteMediaFilesPreviewQuery = `query DeleteMediaFilesPreview($input: DeleteMediaFilesPreviewInput!) {
  deleteMediaFilesPreview(input: $input) {
    preview {${DELETE_PREVIEW_FIELDS}${DELETE_PREVIEW_MEDIA_FILES_FIELDS}
      recycleBinEnabled
    }
    items {
      fileId
      exclusionReason
    }
    fileCount
    failedCount
    stopMonitoringDefault
  }
}`;

export const deleteMediaFilesMutation = `mutation DeleteMediaFiles($input: DeleteMediaFilesInput!) {
  deleteMediaFiles(input: $input) {
    acceptedFileIds
    excludedFiles {
      fileId
      reason
    }
    jobRun {
      id
      jobKey
      displayName
      category
      section
      status
      triggerSource
      startedAt
      completedAt
      summaryJson
      summaryText
      errorText
      progressJson
    }
  }
}`;
