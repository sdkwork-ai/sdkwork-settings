export interface BulkUpdateUserPreferenceItemResult {
  namespace: string;
  preferenceKey: string;
  resourceId: string;
  accepted: true;
  status: 'updated';
}
