# Monitoring and Alerting Guide

## Overview

This guide covers comprehensive monitoring and alerting setup for the Universal Co-Ownership Marketplace Platform. The monitoring stack includes Datadog for infrastructure and application monitoring, Sentry for error tracking, and custom alerting for business-critical events.

## Monitoring Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     Monitoring Stack                         │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐     │
│  │   Datadog    │  │    Sentry    │  │  CloudWatch  │     │
│  │ Infrastructure│  │ Error Track  │  │  AWS Metrics │     │
│  └──────────────┘  └──────────────┘  └──────────────┘     │
│         │                  │                  │             │
│         └──────────────────┴──────────────────┘             │
│                            │                                │
│                    ┌───────▼────────┐                       │
│                    │  Alert Manager │                       │
│                    └───────┬────────┘                       │
│                            │                                │
│         ┌──────────────────┼──────────────────┐            │
│         │                  │                  │            │
│    ┌────▼────┐      ┌─────▼─────┐     ┌─────▼─────┐      │
│    │  Email  │      │   Slack   │     │ PagerDuty │      │
│    └─────────┘      └───────────┘     └───────────┘      │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

## Prerequisites

- Datadog account (Pro or Enterprise plan)
- Sentry account (Team or Business plan)
- AWS account (for CloudWatch)
- Slack workspace (for notifications)
- PagerDuty account (for on-call management)

## Part 1: Datadog Setup

### 1.1 Install Datadog Agent

#### On Backend Servers (AWS ECS)

Add Datadog agent as sidecar container in ECS task definition:

```json
{
  "name": "datadog-agent",
  "image": "public.ecr.aws/datadog/agent:latest",
  "essential": true,
  "environment": [
    {
      "name": "DD_API_KEY",
      "value": "YOUR_DATADOG_API_KEY"
    },
    {
      "name": "DD_SITE",
      "value": "datadoghq.com"
    },
    {
      "name": "ECS_FARGATE",
      "value": "true"
    },
    {
      "name": "DD_APM_ENABLED",
      "value": "true"
    },
    {
      "name": "DD_LOGS_ENABLED",
      "value": "true"
    }
  ],
  "portMappings": [
    {
      "containerPort": 8126,
      "protocol": "tcp"
    }
  ]
}
```

#### On Kubernetes (Alternative)

```bash
helm repo add datadog https://helm.datadoghq.com
helm repo update

helm install datadog-agent datadog/datadog \
  --set datadog.apiKey=YOUR_DATADOG_API_KEY \
  --set datadog.site=datadoghq.com \
  --set datadog.logs.enabled=true \
  --set datadog.apm.enabled=true
```

### 1.2 Configure Rust Application Tracing

Add Datadog tracing to backend:

```toml
# backend/Cargo.toml
[dependencies]
ddtrace = "0.8"
tracing = "0.1"
tracing-subscriber = "0.3"
```

```rust
// backend/src/main.rs
use ddtrace::Tracer;
use tracing_subscriber::layer::SubscriberExt;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize Datadog tracer
    let tracer = Tracer::new()
        .with_service_name("co-ownership-backend")
        .with_env("production")
        .with_version(env!("CARGO_PKG_VERSION"));
    
    // Initialize tracing
    let subscriber = tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(ddtrace::tracing::DatadogLayer::new(tracer));
    
    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set tracing subscriber");

    // Start server
    HttpServer::new(|| {
        App::new()
            .wrap(TracingMiddleware::default())
            // ... routes
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}
```

### 1.3 Create Datadog Dashboards

#### Infrastructure Dashboard

Monitors:
- CPU usage per service
- Memory usage per service
- Network I/O
- Disk usage
- Container health

Create via Datadog UI or API:

```json
{
  "title": "Co-Ownership Platform - Infrastructure",
  "widgets": [
    {
      "definition": {
        "type": "timeseries",
        "requests": [
          {
            "q": "avg:system.cpu.user{service:co-ownership-backend}",
            "display_type": "line"
          }
        ],
        "title": "CPU Usage"
      }
    },
    {
      "definition": {
        "type": "timeseries",
        "requests": [
          {
            "q": "avg:system.mem.used{service:co-ownership-backend}",
            "display_type": "line"
          }
        ],
        "title": "Memory Usage"
      }
    }
  ]
}
