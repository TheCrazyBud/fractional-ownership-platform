# Auto-Scaling Verification Guide

## Overview

This guide provides comprehensive instructions for configuring, testing, and verifying auto-scaling for the co-ownership marketplace platform in production.

## Auto-Scaling Architecture

### Components

1. **Application Auto-Scaling**: ECS service auto-scaling based on CPU/memory/request metrics
2. **Database Auto-Scaling**: RDS storage auto-scaling and read replica management
3. **Load Balancer**: Application Load Balancer (ALB) for traffic distribution
4. **CloudWatch Alarms**: Metric-based triggers for scaling actions

### Scaling Policies

**Target Tracking Scaling**: Maintains target metric value (recommended)
**Step Scaling**: Scales based on metric thresholds
**Scheduled Scaling**: Scales based on time patterns

## ECS Service Auto-Scaling Configuration

### CloudFormation Template

```yaml
# ecs-autoscaling.yaml
Resources:
  # Scalable Target
  BackendScalableTarget:
    Type: AWS::ApplicationAutoScaling::ScalableTarget
    Properties:
      ServiceNamespace: ecs
      ResourceId: !Sub service/${ECSCluster}/${BackendService}
      ScalableDimension: ecs:service:DesiredCount
      MinCapacity: 2
      MaxCapacity: 10
      RoleARN: !GetAtt AutoScalingRole.Arn

  # CPU-Based Target Tracking Policy
  BackendCPUScalingPolicy:
    Type: AWS::ApplicationAutoScaling::ScalingPolicy
    Properties:
      PolicyName: backend-cpu-target-tracking
      PolicyType: TargetTrackingScaling
      ScalingTargetId: !Ref BackendScalableTarget
      TargetTrackingScalingPolicyConfiguration:
        TargetValue: 70.0  # Target 70% CPU utilization
        PredefinedMetricSpecification:
          PredefinedMetricType: ECSServiceAverageCPUUtilization
        ScaleInCooldown: 300   # 5 minutes before scaling in
        ScaleOutCooldown: 60   # 1 minute before scaling out

  # Memory-Based Target Tracking Policy
  BackendMemoryScalingPolicy:
    Type: AWS::ApplicationAutoScaling::ScalingPolicy
    Properties:
      PolicyName: backend-memory-target-tracking
      PolicyType: TargetTrackingScaling
      ScalingTargetId: !Ref BackendScalableTarget
      TargetTrackingScalingPolicyConfiguration:
        TargetValue: 80.0  # Target 80% memory utilization
        PredefinedMetricSpecification:
          PredefinedMetricType: ECSServiceAverageMemoryUtilization
        ScaleInCooldown: 300
        ScaleOutCooldown: 60

  # Request Count-Based Step Scaling Policy
  BackendRequestScalingPolicy:
    Type: AWS::ApplicationAutoScaling::ScalingPolicy
    Properties:
      PolicyName: backend-request-step-scaling
      PolicyType: StepScaling
      ScalingTargetId: !Ref BackendScalableTarget
      StepScalingPolicyConfiguration:
        AdjustmentType: PercentChangeInCapacity
        Cooldown: 60
        MetricAggregationType: Average
        StepAdjustments:
          - MetricIntervalLowerBound: 0
            MetricIntervalUpperBound: 20
            ScalingAdjustment: 10  # Add 10% capacity
          - MetricIntervalLowerBound: 20
            MetricIntervalUpperBound: 40
            ScalingAdjustment: 20  # Add 20% capacity
          - MetricIntervalLowerBound: 40
            ScalingAdjustment: 30  # Add 30% capacity

  # CloudWatch Alarm for Request Count
  HighRequestCountAlarm:
    Type: AWS::CloudWatch::Alarm
    Properties:
      AlarmName: backend-high-request-count
      AlarmDescription: Trigger scaling when request count is high
      MetricName: RequestCountPerTarget
      Namespace: AWS/ApplicationELB
      Statistic: Sum
      Period: 60
      EvaluationPeriods: 2
      Threshold: 1000  # 1000 requests per minute per target
      ComparisonOperator: GreaterThanThreshold
      Dimensions:
        - Name: TargetGroup
          Value: !Ref BackendTargetGroup
      AlarmActions:
        - !Ref BackendRequestScalingPolicy

  # Auto Scaling Role
  AutoScalingRole:
    Type: AWS::IAM::Role
    Properties:
      AssumeRolePolicyDocument:
        Statement:
          - Effect: Allow
            Principal:
              Service: ecs-tasks.amazonaws.com
            Action: sts:AssumeRole
      ManagedPolicyArns:
        - arn:aws:iam::aws:policy/service-role/AmazonEC2ContainerServiceAutoscaleRole
```

### Terraform Configuration

```hcl
# ecs-autoscaling.tf
resource "aws_appautoscaling_target" "backend" {
  max_capacity       = 10
  min_capacity       = 2
  resource_id        = "service/${aws_ecs_cluster.main.name}/${aws_ecs_service.backend.name}"
  scalable_dimension = "ecs:service:DesiredCount"
  service_namespace  = "ecs"
}

resource "aws_appautoscaling_policy" "backend_cpu" {
  name               = "backend-cpu-target-tracking"
  policy_type        = "TargetTrackingScaling"
  resource_id        = aws_appautoscaling_target.backend.resource_id
  scalable_dimension = aws_appautoscaling_target.backend.scalable_dimension
  service_namespace  = aws_appautoscaling_target.backend.service_namespace

  target_tracking_scaling_policy_configuration {
    target_value = 70.0

    predefined_metric_specification {
      predefined_metric_type = "ECSServiceAverageCPUUtilization"
    }

    scale_in_cooldown  = 300
    scale_out_cooldown = 60
  }
}

resource "aws_appautoscaling_policy" "backend_memory" {
  name               = "backend-memory-target-tracking"
  policy_type        = "TargetTrackingScaling"
  resource_id        = aws_appautoscaling_target.backend.resource_id
  scalable_dimension = aws_appautoscaling_target.backend.scalable_dimension
  service_namespace  = aws_appautoscaling_target.backend.service_namespace

  target_tracking_scaling_policy_configuration {
    target_value = 80.0

    predefined_metric_specification {
      predefined_metric_type = "ECSServiceAverageMemoryUtilization"
    }

    scale_in_cooldown  = 300
    scale_out_cooldown = 60
  }
}
```

## RDS Auto-Scaling Configuration

### Storage Auto-Scaling

```bash
# Enable RDS storage auto-scaling
aws rds modify-db-instance \
    --db-instance-identifier marketplace-prod \
    --max-allocated-storage 1000 \
    --apply-immediately

# Verify configuration
aws rds describe-db-instances \
    --db-instance-identifier marketplace-prod \
    --query 'DBInstances[0].[AllocatedStorage,MaxAllocatedStorage]'
```

### Read Replica Auto-Scaling

```yaml
# rds-read-replica-autoscaling.yaml
Resources:
  ReadReplicaScalableTarget:
    Type: AWS::ApplicationAutoScaling::ScalableTarget
    Properties:
      ServiceNamespace: rds
      ResourceId: !Sub cluster:${DBCluster}
      ScalableDimension: rds:cluster:ReadReplicaCount
      MinCapacity: 1
      MaxCapacity: 5
      RoleARN: !GetAtt RDSAutoScalingRole.Arn

  ReadReplicaCPUScalingPolicy:
    Type: AWS::ApplicationAutoScaling::ScalingPolicy
    Properties:
      PolicyName: read-replica-cpu-scaling
      PolicyType: TargetTrackingScaling
      ScalingTargetId: !Ref ReadReplicaScalableTarget
      TargetTrackingScalingPolicyConfiguration:
        TargetValue: 70.0
        PredefinedMetricSpecification:
          PredefinedMetricType: RDSReaderAverageCPUUtilization
        ScaleInCooldown: 300
        ScaleOutCooldown: 60
```

## Auto-Scaling Verification Tests

### Test 1: CPU-Based Scaling

**Objective**: Verify ECS service scales out when CPU exceeds 70%

**Steps:**

1. **Generate CPU Load:**
```bash
# Run CPU-intensive load test
k6 run --vus 200 --duration 10m load-tests/scenarios/cpu-intensive.js
```

2. **Monitor Scaling Events:**
```bash
# Watch ECS service desired count
watch -n 10 'aws ecs describe-services \
    --cluster marketplace-prod \
    --services backend \
    --query "services[0].desiredCount"'

# Monitor CPU utilization
aws cloudwatch get-metric-statistics \
    --namespace AWS/ECS \
    --metric-name CPUUtilization \
    --dimensions Name=ServiceName,Value=backend Name=ClusterName,Value=marketplace-prod \
    --start-time $(date -u -d '10 minutes ago' +%Y-%m-%dT%H:%M:%S) \
    --end-time $(date -u +%Y-%m-%dT%H:%M:%S) \
    --period 60 \
    --statistics Average
```

3. **Verify Scaling:**
- Initial desired count: 2
- CPU reaches 70%+: Desired count increases to 3-4
- Scaling completes within 2 minutes
- CPU stabilizes below 70%

**Success Criteria:**
- ✓ Service scales out when CPU > 70%
- ✓ Scaling completes within 2 minutes
- ✓ CPU returns to target range after scaling
- ✓ No service disruption during scaling

### Test 2: Memory-Based Scaling

**Objective**: Verify ECS service scales out when memory exceeds 80%

**Steps:**

1. **Generate Memory Load:**
```bash
# Run memory-intensive load test
k6 run --vus 300 --duration 10m load-tests/scenarios/memory-intensive.js
```

2. **Monitor Memory Utilization:**
```bash
aws cloudwatch get-metric-statistics \
    --namespace AWS/ECS \
    --metric-name MemoryUtilization \
    --dimensions Name=ServiceName,Value=backend Name=ClusterName,Value=marketplace-prod \
    --start-time $(date -u -d '10 minutes ago' +%Y-%m-%dT%H:%M:%S) \
    --end-time $(date -u +%Y-%m-%dT%H:%M:%S) \
    --period 60 \
    --statistics Average
```

**Success Criteria:**
- ✓ Service scales out when memory > 80%
- ✓ Memory returns to target range after scaling
- ✓ No OOM errors during test

### Test 3: Request Count-Based Scaling

**Objective**: Verify step scaling based on request volume

**Steps:**

1. **Generate High Request Volume:**
```bash
# Gradually increase load
k6 run --stages \
    '1m:100,2m:500,2m:1000,2m:1500,1m:100' \
    load-tests/scenarios/peak-load.js
```

2. **Monitor Scaling Steps:**
```bash
# Watch scaling activities
aws application-autoscaling describe-scaling-activities \
    --service-namespace ecs \
    --resource-id service/marketplace-prod/backend \
    --max-results 10
```

**Success Criteria:**
- ✓ Service scales in steps (10%, 20%, 30%)
- ✓ Scaling responds to request volume changes
- ✓ Service scales down after load decreases

### Test 4: Scale-In Behavior

**Objective**: Verify service scales in gracefully when load decreases

**Steps:**

1. **Generate Load Then Stop:**
```bash
# High load for 5 minutes, then stop
k6 run --vus 500 --duration 5m load-tests/scenarios/peak-load.js
# Wait 10 minutes
sleep 600
```

2. **Monitor Scale-In:**
```bash
# Watch desired count decrease
watch -n 30 'aws ecs describe-services \
    --cluster marketplace-prod \
    --services backend \
    --query "services[0].[desiredCount,runningCount]"'
```

**Success Criteria:**
- ✓ Service waits 5 minutes (cooldown) before scaling in
- ✓ Service scales in gradually (not all at once)
- ✓ Service maintains minimum capacity (2 instances)
- ✓ No request failures during scale-in

### Test 5: Database Storage Auto-Scaling

**Objective**: Verify RDS storage auto-scales when threshold reached

**Steps:**

1. **Monitor Current Storage:**
```bash
aws rds describe-db-instances \
    --db-instance-identifier marketplace-prod \
    --query 'DBInstances[0].[AllocatedStorage,MaxAllocatedStorage,StorageType]'
```

2. **Check Auto-Scaling Events:**
```bash
aws rds describe-events \
    --source-identifier marketplace-prod \
    --source-type db-instance \
    --duration 1440  # Last 24 hours
```

**Success Criteria:**
- ✓ Storage auto-scales when utilization > 90%
- ✓ Storage increases by 10% or 10GB (whichever is greater)
- ✓ No downtime during storage scaling

## Monitoring and Alerting

### CloudWatch Dashboard

Create a dashboard to monitor auto-scaling:

```json
{
  "widgets": [
    {
      "type": "metric",
      "properties": {
        "metrics": [
          ["AWS/ECS", "CPUUtilization", {"stat": "Average"}],
          [".", "MemoryUtilization", {"stat": "Average"}]
        ],
        "period": 60,
        "stat": "Average",
        "region": "us-east-1",
        "title": "ECS Resource Utilization"
      }
    },
    {
      "type": "metric",
      "properties": {
        "metrics": [
          ["AWS/ECS", "DesiredTaskCount"],
          [".", "RunningTaskCount"]
        ],
        "period": 60,
        "stat": "Average",
        "region": "us-east-1",
        "title": "ECS Task Count"
      }
    },
    {
      "type": "metric",
      "properties": {
        "metrics": [
          ["AWS/ApplicationELB", "RequestCountPerTarget"],
          [".", "TargetResponseTime", {"stat": "p95"}]
        ],
        "period": 60,
        "region": "us-east-1",
        "title": "Load Balancer Metrics"
      }
    }
  ]
}
```

### Scaling Alarms

```yaml
# scaling-alarms.yaml
Resources:
  ScalingFailureAlarm:
    Type: AWS::CloudWatch::Alarm
    Properties:
      AlarmName: backend-scaling-failure
      AlarmDescription: Alert when auto-scaling fails
      MetricName: ScalingActivityStatusCode
      Namespace: AWS/ApplicationAutoScaling
      Statistic: Sum
      Period: 300
      EvaluationPeriods: 1
      Threshold: 1
      ComparisonOperator: GreaterThanOrEqualToThreshold
      TreatMissingData: notBreaching
      AlarmActions:
        - !Ref SNSTopic

  HighCPUAlarm:
    Type: AWS::CloudWatch::Alarm
    Properties:
      AlarmName: backend-high-cpu-sustained
      AlarmDescription: Alert when CPU remains high after scaling
      MetricName: CPUUtilization
      Namespace: AWS/ECS
      Statistic: Average
      Period: 300
      EvaluationPeriods: 3
      Threshold: 85
      ComparisonOperator: GreaterThanThreshold
      Dimensions:
        - Name: ServiceName
          Value: backend
        - Name: ClusterName
          Value: marketplace-prod
      AlarmActions:
        - !Ref SNSTopic
```

## Troubleshooting

### Issue: Service Not Scaling Out

**Possible Causes:**
1. Insufficient IAM permissions
2. Incorrect metric configuration
3. Cooldown period not elapsed
4. Max capacity reached

**Solutions:**
```bash
# Check IAM permissions
aws iam get-role-policy \
    --role-name ecsAutoscaleRole \
    --policy-name ecsAutoscalePolicy

# Check scaling policy configuration
aws application-autoscaling describe-scaling-policies \
    --service-namespace ecs \
    --resource-id service/marketplace-prod/backend

# Check scaling activities
aws application-autoscaling describe-scaling-activities \
    --service-namespace ecs \
    --resource-id service/marketplace-prod/backend \
    --max-results 10
```

### Issue: Service Scaling Too Aggressively

**Possible Causes:**
1. Cooldown period too short
2. Target value too low
3. Step adjustments too large

**Solutions:**
```bash
# Increase cooldown period
aws application-autoscaling put-scaling-policy \
    --policy-name backend-cpu-target-tracking \
    --service-namespace ecs \
    --resource-id service/marketplace-prod/backend \
    --scalable-dimension ecs:service:DesiredCount \
    --policy-type TargetTrackingScaling \
    --target-tracking-scaling-policy-configuration '{
        "TargetValue": 70.0,
        "PredefinedMetricSpecification": {
            "PredefinedMetricType": "ECSServiceAverageCPUUtilization"
        },
        "ScaleInCooldown": 600,
        "ScaleOutCooldown": 120
    }'
```

### Issue: Database Connection Pool Exhaustion During Scaling

**Possible Causes:**
1. Connection pool size not adjusted for scaling
2. New instances not warming up properly

**Solutions:**
1. Implement connection pool per-instance sizing
2. Add health check grace period
3. Implement gradual traffic shift

## Best Practices

### 1. Set Appropriate Thresholds
- CPU: 70% for general workloads
- Memory: 80% to prevent OOM
- Request count: Based on load testing results

### 2. Configure Cooldown Periods
- Scale-out: 60-120 seconds (respond quickly)
- Scale-in: 300-600 seconds (prevent flapping)

### 3. Set Realistic Min/Max Capacity
- Min: Enough for baseline load + 1 for redundancy
- Max: Based on budget and expected peak load

### 4. Use Multiple Metrics
- Combine CPU, memory, and request count
- Prevents scaling on single metric spikes

### 5. Test Regularly
- Run load tests monthly
- Verify scaling during peak hours
- Test failure scenarios

### 6. Monitor and Alert
- Track scaling events
- Alert on scaling failures
- Monitor resource utilization trends

## Verification Checklist

- [ ] ECS auto-scaling policies configured
- [ ] RDS storage auto-scaling enabled
- [ ] CloudWatch alarms created
- [ ] Scaling dashboard created
- [ ] CPU-based scaling tested and verified
- [ ] Memory-based scaling tested and verified
- [ ] Request count scaling tested and verified
- [ ] Scale-in behavior tested and verified
- [ ] Database storage scaling verified
- [ ] Connection pool sizing adjusted for scaling
- [ ] Monitoring and alerting configured
- [ ] Runbook created for scaling issues
- [ ] Team trained on scaling behavior

## Summary

Auto-scaling is critical for production readiness:

1. **Configure multiple scaling policies** (CPU, memory, requests)
2. **Set appropriate thresholds** based on load testing
3. **Test all scaling scenarios** before production
4. **Monitor scaling events** continuously
5. **Adjust configuration** based on real-world behavior

Following this guide ensures the platform can handle variable load efficiently and cost-effectively.
