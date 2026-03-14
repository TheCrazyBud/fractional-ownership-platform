# Secrets Manager Module

# Database URL Secret
resource "aws_secretsmanager_secret" "database_url" {
  name        = "${var.project_name}/${var.environment}/database-url"
  description = "Database connection URL"
  
  recovery_window_in_days = var.recovery_window_in_days
  
  tags = merge(
    var.tags,
    {
      Name = "${var.project_name}-${var.environment}-database-url"
    }
  )
}

resource "aws_secretsmanager_secret_version" "database_url" {
  secret_id     = aws_secretsmanager_secret.database_url.id
  secret_string = var.database_url
}

# Redis URL Secret
resource "aws_secretsmanager_secret" "redis_url" {
  name        = "${var.project_name}/${var.environment}/redis-url"
  description = "Redis connection URL"
  
  recovery_window_in_days = var.recovery_window_in_days
  
  tags = merge(
    var.tags,
    {
      Name = "${var.project_name}-${var.environment}-redis-url"
    }
  )
}

resource "aws_secretsmanager_secret_version" "redis_url" {
  secret_id     = aws_secretsmanager_secret.redis_url.id
  secret_string = var.redis_url
}

# JWT Secret
resource "aws_secretsmanager_secret" "jwt_secret" {
  name        = "${var.project_name}/${var.environment}/jwt-secret"
  description = "JWT signing secret"
  
  recovery_window_in_days = var.recovery_window_in_days
  
  tags = merge(
    var.tags,
    {
      Name = "${var.project_name}-${var.environment}-jwt-secret"
    }
  )
}

resource "aws_secretsmanager_secret_version" "jwt_secret" {
  secret_id     = aws_secretsmanager_secret.jwt_secret.id
  secret_string = var.jwt_secret
}

# Datadog API Key Secret
resource "aws_secretsmanager_secret" "datadog_api_key" {
  name        = "${var.project_name}/${var.environment}/datadog-api-key"
  description = "Datadog API key"
  
  recovery_window_in_days = var.recovery_window_in_days
  
  tags = merge(
    var.tags,
    {
      Name = "${var.project_name}-${var.environment}-datadog-api-key"
    }
  )
}

resource "aws_secretsmanager_secret_version" "datadog_api_key" {
  secret_id     = aws_secretsmanager_secret.datadog_api_key.id
  secret_string = var.datadog_api_key
}

# Rotation Lambda (optional)
resource "aws_secretsmanager_secret_rotation" "database_url" {
  count = var.enable_rotation ? 1 : 0
  
  secret_id           = aws_secretsmanager_secret.database_url.id
  rotation_lambda_arn = var.rotation_lambda_arn
  
  rotation_rules {
    automatically_after_days = 30
  }
}
