/** Command/mutation data payload shape. */
export interface SdkWorkCommandData {
  accepted: true;
  /** Optional resource identifier affected by the command. */
  resourceId?: string;
  /** Optional command status. */
  status?: string;
}
