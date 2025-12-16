#!/usr/bin/env bash
set -euo pipefail

CLUSTER_NAME="$1"
ENVOY_VALUES_PATH=k8s/envoy-values-dev.yaml
GATEWAYCLASS_PATH=k8s/gatewayclass.yaml
GATEWAY_PATH=k8s/gateway.yaml

# Check if minikube is running; if not, start it
MINIKUBE_STATUS=$(minikube -p ${CLUSTER_NAME} status --format '{{.Host}}' || true)
if [[ ! ${MINIKUBE_STATUS} =~ 'Running' ]]; then
  minikube -p ${CLUSTER_NAME} start
  minikube -p ${CLUSTER_NAME} addons enable metrics-server
fi

# Set up Docker environment to use minikube's Docker daemon
eval $(minikube -p ${CLUSTER_NAME} docker-env)
minikube profile ${CLUSTER_NAME}

# Install Envoy
if ! kubectl get deployment -n envoy-gateway-system envoy-gateway > /dev/null 2>&1; then
  echo "Installing Envoy..."
  helm install eg oci://docker.io/envoyproxy/gateway-helm \
    --version v1.6.0 -n envoy-gateway-system --create-namespace \
    -f ${ENVOY_VALUES_PATH}
  kubectl wait --timeout=5m -n envoy-gateway-system deployment/envoy-gateway --for=condition=Available
fi

echo "Installing Gateway class..."
kubectl apply -f ${GATEWAYCLASS_PATH}
echo "Installing Gateway..."
kubectl apply -f ${GATEWAY_PATH}

skaffold config set --global collect-metrics false
skaffold config set --kube-context ${CLUSTER_NAME} local-cluster true

# Create secrets
echo "Creating secrets from .env file..."
kubectl create secret generic ${CLUSTER_NAME}-secret --from-env-file=.env \
  --dry-run=client -o yaml | kubectl apply -f -

echo "Development environment is set up on the minikube cluster '${CLUSTER_NAME}'."

skaffold dev --port-forward
