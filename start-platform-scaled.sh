#!/bin/bash
# Start Co-Ownership Platform with Load Balancing
# Multiple backend instances behind Nginx load balancer

echo "========================================"
echo "Co-Ownership Platform - Scaled Deployment"
echo "========================================"
echo ""

# Check if Docker is running
echo "Checking Docker..."
if ! docker info > /dev/null 2>&1; then
    echo "✗ Docker is not running"
    echo "  Please start Docker and try again"
    exit 1
fi
echo "✓ Docker is running"
echo ""

# Create nginx logs directory
if [ ! -d "nginx-logs" ]; then
    mkdir -p nginx-logs
    echo "✓ Created nginx-logs directory"
fi

# Stop any existing containers
echo "Stopping existing containers..."
docker-compose -f docker-compose.scaled.yml down > /dev/null 2>&1
echo "✓ Containers stopped"
echo ""

# Start the scaled platform
echo "========================================"
echo "Starting Scaled Platform"
echo "========================================"
echo ""

echo "Starting infrastructure services..."
docker-compose -f docker-compose.scaled.yml up -d postgres redis rabbitmq

echo ""
echo "Waiting for infrastructure to be ready..."
sleep 10

echo ""
echo "Building and starting backend instances..."
docker-compose -f docker-compose.scaled.yml up -d --build backend-1 backend-2 backend-3

echo ""
echo "Waiting for backend instances to be ready..."
sleep 15

echo ""
echo "Starting Nginx load balancer..."
docker-compose -f docker-compose.scaled.yml up -d nginx

echo ""
echo "Waiting for load balancer to be ready..."
sleep 5

echo ""
echo "========================================"
echo "Platform Started Successfully!"
echo "========================================"
echo ""

# Check service status
echo "Service Status:"
echo ""

services=(
    "co-ownership-postgres:PostgreSQL"
    "co-ownership-redis:Redis"
    "co-ownership-rabbitmq:RabbitMQ"
    "co-ownership-backend-1:Backend Instance 1"
    "co-ownership-backend-2:Backend Instance 2"
    "co-ownership-backend-3:Backend Instance 3"
    "co-ownership-nginx:Nginx Load Balancer"
)

for service in "${services[@]}"; do
    IFS=':' read -r container name <<< "$service"
    status=$(docker inspect -f '{{.State.Status}}' "$container" 2>&1)
    if [ "$status" = "running" ]; then
        echo "  ✓ $name"
    else
        echo "  ✗ $name - $status"
    fi
done

echo ""
echo "========================================"
echo "Access Points"
echo "========================================"
echo ""
echo "Load Balanced API:"
echo "  http://localhost:8080"
echo ""
echo "Infrastructure:"
echo "  PostgreSQL:        localhost:5432"
echo "  Redis:             localhost:6379"
echo "  RabbitMQ UI:       http://localhost:15672"
echo "  Solana RPC:        (disabled - GLIBC compatibility)"
echo ""
echo "Monitoring:"
echo "  Nginx Status:      http://localhost:8080/nginx-status"
echo "  Health Check:      http://localhost:8080/health"
echo ""

echo "========================================"
echo "Load Balancing Configuration"
echo "========================================"
echo ""
echo "Algorithm:         Least Connections"
echo "Backend Instances: 3"
echo "Max Fails:         3 per instance"
echo "Fail Timeout:      30 seconds"
echo "Rate Limiting:     100 req/s (API), 10 req/s (Auth)"
echo ""

echo "========================================"
echo "Useful Commands"
echo "========================================"
echo ""
echo "View all logs:"
echo "  docker-compose -f docker-compose.scaled.yml logs -f"
echo ""
echo "View backend logs:"
echo "  docker-compose -f docker-compose.scaled.yml logs -f backend-1 backend-2 backend-3"
echo ""
echo "View nginx logs:"
echo "  docker-compose -f docker-compose.scaled.yml logs -f nginx"
echo ""
echo "Scale backend instances:"
echo "  docker-compose -f docker-compose.scaled.yml up -d --scale backend-1=5"
echo ""
echo "Stop platform:"
echo "  docker-compose -f docker-compose.scaled.yml down"
echo ""
echo "Restart a backend instance:"
echo "  docker-compose -f docker-compose.scaled.yml restart backend-1"
echo ""

echo "Platform is ready for load testing!"
echo ""
