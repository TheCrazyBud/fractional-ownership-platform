# Secrets Manager Module Outputs

output "database_url_secret_arn" {
  description = "Database URL secret ARN"
  value       = aws_secretsmanager_secret.database_url.arn
}

output "redis_url_secret_arn" {
  description = "Redis URL secret ARN"
  value       = aws_secretsmanager_secret.redis_url.arn
}

output "jwt_secret_arn" {
  description = "JWT secret ARN"
  value       = aws_secretsmanager_secret.jwt_secret.arn
}

output "datadog_api_key_secret_arn" {
  description = "Datadog API key secret ARN"
  value       = aws_secretsmanager_secret.datadog_api_key.arn
}
