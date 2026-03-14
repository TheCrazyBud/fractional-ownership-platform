# Provider Configuration

provider "aws" {
  region = var.aws_region
  
  default_tags {
    tags = {
      Project     = "co-ownership-marketplace"
      ManagedBy   = "terraform"
      Environment = var.environment
    }
  }
}

provider "datadog" {
  api_key = var.datadog_api_key
  app_key = var.datadog_app_key
  api_url = "https://api.datadoghq.com/"
}

# Data sources
data "aws_caller_identity" "current" {}
data "aws_region" "current" {}
data "aws_availability_zones" "available" {
  state = "available"
}
