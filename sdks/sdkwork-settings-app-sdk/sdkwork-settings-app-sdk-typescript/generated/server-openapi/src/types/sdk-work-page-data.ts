import type { PageInfo } from './page-info';

/** List/search data payload shape. */
export interface SdkWorkPageData {
  items: unknown[];
  pageInfo: PageInfo;
}
