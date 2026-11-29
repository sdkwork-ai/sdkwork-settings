/** Pagination metadata for SdkWorkPageData. See API_SPEC.md §16. */
export interface PageInfo {
  /** Pagination mode used for this response. */
  mode: 'offset' | 'cursor';
  /** Current one-based page index when mode is offset. */
  page?: number;
  /** Effective page size for this response. */
  pageSize?: number;
  /** Total rows matching the filter when mode is offset. */
  totalItems?: string;
  /** Total pages when mode is offset. */
  totalPages?: number;
  /** Opaque next-page token when mode is cursor and hasMore is true. */
  nextCursor?: string | null;
  /** Whether another page exists. */
  hasMore?: boolean;
}
