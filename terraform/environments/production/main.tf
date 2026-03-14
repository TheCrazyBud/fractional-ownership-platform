# Production Environment Configuration

terraform {
  backend "s3" {
    bucket         = "co-ownership-terraform-state"
    key            = "production/terraform.tfstate"
    region         = "us-east-1"
    encrypt        = true
    dynamodb_table = "terraform-state-lock"
  }
}

# Local variables
locals {
  environment = "production"
  aws_region  = "us-east-1"
  
  availability_zones = [
    "us-east-1a",
    "us-east-1b",
    "us-east-1c"
  ]
  
  tags = {
    Environment = "production"
    Project     = var.project_name
    ManagedBy   = "terraform"
  }
}

# VPC Module
module "vpc" {
  source = "../../modules/vpc"
  
  project_name       = var.project_name
  environment        = local.environment
  vpc_cidr           = "10.0.0.0/16"
  availability_zones = local.availability_zones
  
  tags = local.tags
}

# Security Groups Module
module "security_groups" {
  source = "../../modules/security-groups"
  
  project_name = var.project_name
  environment  = local.environment
  vpc_id       = module.vpc.vpc_id
  
  tags = local.tags
}

# RDS Module
module "rds" {
  source = "../../modules/rds"
  
  project_name            = var.project_name
  environment             = local.environment
  instance_class          = "db.t3.medium"
  allocated_storage       = 100
  master_password         = var.db_master_password
  multi_az                = true
  backup_retention_period = 30
  deletion_protection     = true
  skip_final_snapshot     = false
  
  private_subnet_ids = module.vpc.private_subnet_ids
  security_group_id  = module.security_groups.rds_security_group_id
  alarm_actions      = [aws_sns_topic.alerts.arn]
  
  tags = local.tags
}

# ElastiCache Module
module "elasticache" {
  source = "../../modules/elasticache"
  
  project_name               = var.project_name
  environment                = local.environment
  node_type                  = "cache.t3.medium"
  num_cache_nodes            = 2
  automatic_failover_enabled = true
  multi_az_enabled           = true
  auth_token                 = var.redis_auth_token
  snapshot_retention_limit   = 7
  
  private_subnet_ids    = module.vpc.private_subnet_ids
  security_group_id     = module.security_groups.elasticache_security_group_id
  notification_topic_arn = aws_sns_topic.alerts.arn
  alarm_actions         = [aws_sns_topic.alerts.arn]
  
  tags = local.tags
}

# ALB Module
module "alb" {
  source = "../../modules/alb"
  
  project_name       = var.project_name
  environment        = local.environment
  vpc_id             = module.vpc.vpc_id
  public_subnet_ids  = module.vpc.public_subnet_ids
  security_group_id  = module.security_groups.alb_security_group_id
  certificate_arn    = var.acm_certificate_arn
  deletion_protection = true
  access_logs_enabled = true
  access_logs_bucket  = aws_s3_bucket.alb_logs.id
  alarm_actions      = [aws_sns_topic.alerts.arn]
  
  tags = local.tags
}

# Secrets Module
module "secrets" {
  source = "../../modules/secrets"
  
  project_name    = var.project_name
  environment     = local.environment
  database_url    = "postgres://${module.rds.db_instance_address}:5432/${module.rds.db_name}"
  redis_url       = "redis://${module.elasticache.primary_endpoint_address}:6379"
  jwt_secret      = var.jwt_secret
  datadog_api_key = var.datadog_api_key
  
  tags = local.tags
}

# ECS Fargate Module
module "ecs" {
  source = "../../modules/ecs-fargate"
  
  project_name      = var.project_name
  environment       = local.environment
  container_image   = var.container_image
  task_cpu          = "1024"
  task_memory       = "2048"
  desired_count     = 3
  min_capacity      = 2
  max_capacity      = 10
  
  private_subnet_ids = module.vpc.private_subnet_ids
  security_group_id  = module.security_groups.ecs_tasks_security_group_id
  target_group_arn   = module.alb.target_group_arn
  alb_listener_arn   = module.alb.alb_arn
  
  database_url_secret_arn = module.secrets.database_url_secret_arn
  redis_url_secret_arn    = module.secrets.redis_url_secret_arn
  
  tags = local.tags
}

# SNS Topic for Alerts
resource "aws_sns_topic" "alerts" {
  name = "${var.project_name}-${local.environment}-alerts"
  
  tags = local.tags
}

resource "aws_sns_topic_subscription" "alerts_email" {
  topic_arn = aws_sns_topic.alerts.arn
  protocol  = "email"
  endpoint  = var.alert_email
}

# S3 Bucket for ALB Logs
resource "aws_s3_bucket" "alb_logs" {
  bucket = "${var.project_name}-${local.environment}-alb-logs"
  
  tags = local.tags
}

resource "aws_s3_bucket_lifecycle_configuration" "alb_logs" {
  bucket = aws_s3_bucket.alb_logs.id
  
  rule {
    id     = "delete-old-logs"
    status = "Enabled"
    
    expiration {
      days = 90
    }
  }
}

# Outputs
output "alb_dns_name" {
  description = "ALB DNS name"
  value       = module.alb.alb_dns_name
}

output "ecs_cluster_name" {
  description = "ECS cluster name"
  value       = module.ecs.cluster_name
}

output "rds_endpoint" {
  description = "RDS endpoint"
  value       = module.rds.db_instance_endpoint
  sensitive   = true
}

output "redis_endpoint" {
  description = "Redis endpoint"
  value       = module.elasticache.primary_endpoint_address
  sensitive   = true
}
