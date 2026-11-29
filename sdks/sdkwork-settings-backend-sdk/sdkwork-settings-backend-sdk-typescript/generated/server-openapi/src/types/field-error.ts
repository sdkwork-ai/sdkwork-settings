/** Field-level validation error. */
export interface FieldError {
  /** JSON Pointer or dot-path to the invalid field. */
  field: string;
  /** Safe validation message for logs and optional UI display. */
  message: string;
  /** Optional field-level validation subcode when ProblemDetail.code is 40001. */
  code?: number;
}
