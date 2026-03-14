#!/bin/bash

# Database Migration Script for Co-Ownership Marketplace
# This script handles database creation and migration execution

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Load environment variables
if [ -f .env ]; then
    export $(cat .env | grep -v '^#' | xargs)
else
    echo -e "${RED}Error: .env file not found${NC}"
    echo "Please copy .env.example to .env and configure your database settings"
    exit 1
fi

# Check if DATABASE_URL is set
if [ -z "$DATABASE_URL" ]; then
    echo -e "${RED}Error: DATABASE_URL not set in .env${NC}"
    exit 1
fi

echo -e "${GREEN}Co-Ownership Marketplace - Database Migration${NC}"
echo "================================================"
echo ""

# Function to check if PostgreSQL is running
check_postgres() {
    echo -e "${YELLOW}Checking PostgreSQL connection...${NC}"
    if psql "$DATABASE_URL" -c '\q' 2>/dev/null; then
        echo -e "${GREEN}✓ PostgreSQL is running${NC}"
        return 0
    else
        echo -e "${RED}✗ Cannot connect to PostgreSQL${NC}"
        echo "Please ensure PostgreSQL is running and DATABASE_URL is correct"
        return 1
    fi
}

# Function to create database
create_database() {
    echo -e "${YELLOW}Creating database...${NC}"
    cd backend
    if sqlx database create 2>/dev/null; then
        echo -e "${GREEN}✓ Database created successfully${NC}"
    else
        echo -e "${YELLOW}Database already exists or creation failed${NC}"
    fi
    cd ..
}

# Function to run migrations
run_migrations() {
    echo -e "${YELLOW}Running migrations...${NC}"
    cd backend
    if sqlx migrate run; then
        echo -e "${GREEN}✓ Migrations completed successfully${NC}"
    else
        echo -e "${RED}✗ Migration failed${NC}"
        exit 1
    fi
    cd ..
}

# Function to check migration status
check_status() {
    echo -e "${YELLOW}Checking migration status...${NC}"
    cd backend
    sqlx migrate info
    cd ..
}

# Function to revert last migration
revert_migration() {
    echo -e "${YELLOW}Reverting last migration...${NC}"
    cd backend
    if sqlx migrate revert; then
        echo -e "${GREEN}✓ Migration reverted successfully${NC}"
    else
        echo -e "${RED}✗ Revert failed${NC}"
        exit 1
    fi
    cd ..
}

# Function to reset database
reset_database() {
    echo -e "${RED}WARNING: This will drop and recreate the database!${NC}"
    read -p "Are you sure? (yes/no): " confirm
    if [ "$confirm" = "yes" ]; then
        echo -e "${YELLOW}Dropping database...${NC}"
        cd backend
        sqlx database drop -y
        echo -e "${YELLOW}Creating database...${NC}"
        sqlx database create
        echo -e "${YELLOW}Running migrations...${NC}"
        sqlx migrate run
        echo -e "${GREEN}✓ Database reset complete${NC}"
        cd ..
    else
        echo "Reset cancelled"
    fi
}

# Main script logic
case "${1:-run}" in
    create)
        check_postgres && create_database
        ;;
    run)
        check_postgres && run_migrations
        ;;
    status)
        check_postgres && check_status
        ;;
    revert)
        check_postgres && revert_migration
        ;;
    reset)
        check_postgres && reset_database
        ;;
    setup)
        check_postgres && create_database && run_migrations && check_status
        ;;
    *)
        echo "Usage: $0 {create|run|status|revert|reset|setup}"
        echo ""
        echo "Commands:"
        echo "  create  - Create the database"
        echo "  run     - Run pending migrations"
        echo "  status  - Check migration status"
        echo "  revert  - Revert the last migration"
        echo "  reset   - Drop and recreate database (WARNING: destructive)"
        echo "  setup   - Complete setup (create + run + status)"
        exit 1
        ;;
esac

echo ""
echo -e "${GREEN}Done!${NC}"
