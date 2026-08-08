variable "tenant_name" {
  description = "Friendly Auth0 tenant name."
  type        = string
  default     = "FidesLayer"
}

variable "api_name" {
  description = "Auth0 API/resource-server display name."
  type        = string
  default     = "FidesLayer API"
}

variable "api_identifier" {
  description = "Stable API audience and resource-server identifier."
  type        = string
}

variable "spa_name" {
  description = "Auth0 SPA display name."
  type        = string
  default     = "Default App"
}

variable "callbacks" {
  description = "Allowed SPA callback URLs."
  type        = list(string)
}

variable "allowed_logout_urls" {
  description = "Allowed SPA logout URLs."
  type        = list(string)
}

variable "allowed_origins" {
  description = "Allowed SPA origins."
  type        = list(string)
}

variable "web_origins" {
  description = "Allowed SPA web origins."
  type        = list(string)
}

variable "manage_tenant" {
  description = "Whether this module manages tenant-level settings. Keep false until the tenant has been inventoried."
  type        = bool
  default     = false
}

variable "manage_passwordless_email" {
  description = "Whether this module manages the existing Passwordless Email connection. Import it before applying."
  type        = bool
  default     = false
}

variable "manage_email_provider" {
  description = "Whether this module manages the tenant-level Resend SMTP email provider. Import the existing provider before applying."
  type        = bool
  default     = false
}

variable "email_provider_from_address" {
  description = "Verified Resend sender address used by Auth0 transactional email."
  type        = string
  default     = "auth@fideslayer.com"
}

variable "resend_smtp_api_key" {
  description = "Resend API key used as the SMTP password. Supply it only as TF_VAR_resend_smtp_api_key."
  type        = string
  default     = null
  nullable    = true
  sensitive   = true
}
