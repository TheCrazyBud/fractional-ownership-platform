# MaxMind GeoIP Database Setup Guide

## Overview

The jurisdiction determination feature uses MaxMind's GeoLite2 database to determine user location from IP addresses. This guide explains how to set up the database for development and production.

## Quick Start

### 1. Sign Up for MaxMind Account

1. Go to https://www.maxmind.com/en/geolite2/signup
2. Create a free account
3. Verify your email address
4. Log in to your account

### 2. Generate License Key

1. Navigate to "Account" → "Manage License Keys"
2. Click "Generate new license key"
3. Give it a name (e.g., "Co-Ownership Marketplace Dev")
4. Select "No" for "Will this key be used for GeoIP Update?"
5. Click "Confirm"
6. **Save the license key** - you won't be able to see it again!

### 3. Download GeoLite2-City Database

#### Option A: Manual Download (Recommended for Development)

1. Go to https://www.maxmind.com/en/accounts/current/geoip/downloads
2. Find "GeoLite2 City" in the list
3. Click "Download GZIP" for the binary format (.mmdb)
4. Extract the downloaded file:
   ```bash
   tar -xzf GeoLite2-City_*.tar.gz
   ```
5. Copy the .mmdb file to your project:
   ```bash
   mkdir -p data
   cp GeoLite2-City_*/GeoLite2-City.mmdb data/
   ```

#### Option B: Using geoipupdate (Recommended for Production)

1. Install geoipupdate:
   ```bash
   # Ubuntu/Debian
   sudo apt-get install geoipupdate
   
   # macOS
   brew install geoipupdate
   
   # From source
   # See: https://github.com/maxmind/geoipupdate
   ```

2. Configure geoipupdate:
   ```bash
   sudo nano /etc/GeoIP.conf
   ```
   
   Add your account details:
   ```
   AccountID YOUR_ACCOUNT_ID
   LicenseKey YOUR_LICENSE_KEY
   EditionIDs GeoLite2-City
   ```

3. Run geoipupdate:
   ```bash
   sudo geoipupdate
   ```
   
   This will download the database to `/usr/share/GeoIP/` or `/var/lib/GeoIP/`

### 4. Configure Application

The application will automatically look for the database in these locations (in order):

1. `data/GeoLite2-City.mmdb` (relative to project root)
2. `/usr/share/GeoIP/GeoLite2-City.mmdb`
3. `/var/lib/GeoIP/GeoLite2-City.mmdb`
4. Path specified in `GEOIP_DATABASE_PATH` environment variable

#### Option A: Use Default Location

If you placed the file in `data/GeoLite2-City.mmdb`, no configuration is needed.

#### Option B: Use Custom Location

Set the environment variable:

```bash
# In .env file
GEOIP_DATABASE_PATH=/path/to/GeoLite2-City.mmdb

# Or export in shell
export GEOIP_DATABASE_PATH=/path/to/GeoLite2-City.mmdb
```

### 5. Verify Installation

Run the application and check the logs:

```bash
cd backend
cargo run
```

You should see:
```
INFO  backend::services::jurisdiction > Loaded GeoIP database from: data/GeoLite2-City.mmdb
```

If the database is not found, you'll see:
```
WARN  backend::services::jurisdiction > GeoIP database not available, skipping IP lookup
```

## Production Setup

### Automated Updates

MaxMind updates the GeoLite2 databases weekly. Set up automatic updates:

#### Using geoipupdate with Cron

1. Install and configure geoipupdate (see above)

2. Create a cron job:
   ```bash
   sudo crontab -e
   ```
   
   Add this line to update weekly on Sundays at 2 AM:
   ```
   0 2 * * 0 /usr/bin/geoipupdate
   ```

3. Restart your application after updates to reload the database

#### Using Docker

If running in Docker, add to your Dockerfile:

```dockerfile
# Install geoipupdate
RUN apt-get update && apt-get install -y geoipupdate

# Copy GeoIP configuration
COPY GeoIP.conf /etc/GeoIP.conf

# Download database during build
RUN geoipupdate

# Or mount as volume at runtime
VOLUME ["/usr/share/GeoIP"]
```

### Docker Compose Example

```yaml
version: '3.8'

services:
  backend:
    build: ./backend
    environment:
      - GEOIP_DATABASE_PATH=/data/GeoLite2-City.mmdb
    volumes:
      - geoip-data:/data
    depends_on:
      - geoip-updater

  geoip-updater:
    image: maxmindinc/geoipupdate
    environment:
      - GEOIPUPDATE_ACCOUNT_ID=${MAXMIND_ACCOUNT_ID}
      - GEOIPUPDATE_LICENSE_KEY=${MAXMIND_LICENSE_KEY}
      - GEOIPUPDATE_EDITION_IDS=GeoLite2-City
      - GEOIPUPDATE_FREQUENCY=168  # Update weekly (hours)
    volumes:
      - geoip-data:/usr/share/GeoIP

volumes:
  geoip-data:
```

### Kubernetes Example

```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: geoip-config
data:
  GeoIP.conf: |
    AccountID YOUR_ACCOUNT_ID
    LicenseKey YOUR_LICENSE_KEY
    EditionIDs GeoLite2-City

---
apiVersion: batch/v1
kind: CronJob
metadata:
  name: geoip-updater
spec:
  schedule: "0 2 * * 0"  # Weekly on Sundays at 2 AM
  jobTemplate:
    spec:
      template:
        spec:
          containers:
          - name: geoipupdate
            image: maxmindinc/geoipupdate
            volumeMounts:
            - name: geoip-data
              mountPath: /usr/share/GeoIP
            - name: geoip-config
              mountPath: /etc/GeoIP.conf
              subPath: GeoIP.conf
          volumes:
          - name: geoip-data
            persistentVolumeClaim:
              claimName: geoip-data
          - name: geoip-config
            configMap:
              name: geoip-config
          restartPolicy: OnFailure

---
apiVersion: v1
kind: PersistentVolumeClaim
metadata:
  name: geoip-data
spec:
  accessModes:
    - ReadWriteMany
  resources:
    requests:
      storage: 100Mi
```

## Testing

### Test with Known IP Addresses

You can test the geolocation with these public IP addresses:

```bash
# Google DNS (US)
curl -X POST http://localhost:8080/api/jurisdiction/determine \
  -H "Authorization: Bearer $JWT_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"ip_address": "8.8.8.8"}'

# Cloudflare DNS (US)
curl -X POST http://localhost:8080/api/jurisdiction/determine \
  -H "Authorization: Bearer $JWT_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"ip_address": "1.1.1.1"}'

# BBC (UK)
curl -X POST http://localhost:8080/api/jurisdiction/determine \
  -H "Authorization: Bearer $JWT_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"ip_address": "151.101.0.81"}'
```

### Test Fallback to KYC Data

If you don't provide an IP address or the IP lookup fails, the system will fall back to KYC data:

```bash
curl -X POST http://localhost:8080/api/jurisdiction/determine \
  -H "Authorization: Bearer $JWT_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{}'
```

## Troubleshooting

### Database Not Found

**Error**: `GeoIP database not found`

**Solutions**:
1. Verify the file exists: `ls -la data/GeoLite2-City.mmdb`
2. Check file permissions: `chmod 644 data/GeoLite2-City.mmdb`
3. Set `GEOIP_DATABASE_PATH` environment variable
4. Check application logs for the paths being checked

### Database Corrupted

**Error**: `Failed to load GeoIP database`

**Solutions**:
1. Re-download the database
2. Verify the file is not corrupted: `file data/GeoLite2-City.mmdb`
3. Check disk space: `df -h`

### IP Address Not Found

**Error**: `IP address not found in GeoIP database`

**Solutions**:
1. This is normal for private IP addresses (192.168.x.x, 10.x.x.x, etc.)
2. The system will automatically fall back to KYC data
3. For testing, use public IP addresses (see Testing section)

### Database Out of Date

**Symptom**: Inaccurate geolocation results

**Solutions**:
1. Update the database: `sudo geoipupdate`
2. Set up automatic updates (see Production Setup)
3. Restart the application to reload the database

## Database Information

### File Size
- GeoLite2-City: ~70 MB (compressed), ~100 MB (uncompressed)

### Update Frequency
- MaxMind updates GeoLite2 databases weekly (every Tuesday)

### Accuracy
- Country: ~99.8% accuracy
- City: ~80% accuracy within 50km radius
- Note: Accuracy varies by region and IP type

### License
- GeoLite2 databases are distributed under the Creative Commons Attribution-ShareAlike 4.0 International License
- See: https://dev.maxmind.com/geoip/geolite2-free-geolocation-data

## Alternative Solutions

If you cannot use MaxMind GeoLite2:

### 1. IP2Location
- Similar to MaxMind
- Free and paid tiers
- https://www.ip2location.com/

### 2. ipapi
- REST API (no local database)
- Free tier: 1,000 requests/month
- https://ipapi.com/

### 3. ipstack
- REST API
- Free tier: 10,000 requests/month
- https://ipstack.com/

### 4. GeoJS
- Free REST API
- No registration required
- https://www.geojs.io/

To use an alternative, modify `backend/src/services/jurisdiction.rs` to call the API instead of using the local database.

## Security Considerations

1. **IP Spoofing**: IP addresses can be spoofed. Always verify jurisdiction with KYC data.
2. **VPN/Proxy**: Users may use VPNs or proxies. Consider integrating VPN detection.
3. **Privacy**: Store IP addresses securely and comply with GDPR/privacy regulations.
4. **Rate Limiting**: Implement rate limiting on jurisdiction determination endpoints.

## Support

For issues with MaxMind:
- Documentation: https://dev.maxmind.com/geoip/docs
- Support: https://support.maxmind.com/

For issues with this implementation:
- See: docs/TASK_6.4_JURISDICTION_DETERMINATION.md
- Check application logs
- Contact the development team
