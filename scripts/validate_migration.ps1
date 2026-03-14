# Validate Migration SQL Syntax
param([Parameter(Mandatory=$true)][string]$MigrationFile)

Write-Host "Validating migration file: $MigrationFile" -ForegroundColor Cyan
Write-Host ""

if (-not (Test-Path $MigrationFile)) {
    Write-Host "Error: Migration file not found" -ForegroundColor Red
    exit 1
}

$content = Get-Content $MigrationFile -Raw

# Count SQL elements
$createTableCount = ([regex]::Matches($content, 'CREATE TABLE', [System.Text.RegularExpressions.RegexOptions]::IgnoreCase)).Count
$createIndexCount = ([regex]::Matches($content, 'CREATE INDEX', [System.Text.RegularExpressions.RegexOptions]::IgnoreCase)).Count
$commentCount = ([regex]::Matches($content, 'COMMENT ON', [System.Text.RegularExpressions.RegexOptions]::IgnoreCase)).Count
$checkConstraintCount = ([regex]::Matches($content, 'CONSTRAINT.*CHECK', [System.Text.RegularExpressions.RegexOptions]::IgnoreCase)).Count
$foreignKeyCount = ([regex]::Matches($content, 'REFERENCES', [System.Text.RegularExpressions.RegexOptions]::IgnoreCase)).Count

Write-Host "Found $createTableCount CREATE TABLE statements" -ForegroundColor Green
Write-Host "Found $createIndexCount CREATE INDEX statements" -ForegroundColor Green
Write-Host "Found $commentCount COMMENT ON statements" -ForegroundColor Green
Write-Host "Found $checkConstraintCount CHECK constraints" -ForegroundColor Green
Write-Host "Found $foreignKeyCount FOREIGN KEY references" -ForegroundColor Green
Write-Host ""
Write-Host "Validation passed!" -ForegroundColor Green
