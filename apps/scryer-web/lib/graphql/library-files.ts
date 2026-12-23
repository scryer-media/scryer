import { DELETE_PREVIEW_FIELDS } from "./queries.ts";

export const libraryMediaFilesPageQuery = `query LibraryMediaFilesPage(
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
    items {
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
    totalCount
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
    preview {${DELETE_PREVIEW_FIELDS}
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
