data "aws_ssm_parameter" "operator_token" {
  name            = "/ahara/antropy/operator-token"
  with_decryption = true
}

resource "kubernetes_namespace_v1" "antropy" {
  metadata {
    name = "antropy"
    labels = {
      "app.kubernetes.io/managed-by" = "terraform"
      "app.kubernetes.io/part-of"    = "antropy"
    }
  }
}

resource "kubernetes_secret_v1" "operator_token" {
  metadata {
    name      = "antropy-operator"
    namespace = kubernetes_namespace_v1.antropy.metadata[0].name
  }

  data = {
    BIOTROPY_OPERATOR_TOKEN = data.aws_ssm_parameter.operator_token.value
  }
}

resource "kubernetes_persistent_volume_claim_v1" "state" {
  wait_until_bound = false

  metadata {
    name      = "biotropy-state"
    namespace = kubernetes_namespace_v1.antropy.metadata[0].name
  }

  spec {
    access_modes       = ["ReadWriteOnce"]
    storage_class_name = "local-path"
    resources {
      requests = {
        storage = "20Gi"
      }
    }
  }
}

resource "kubernetes_deployment_v1" "simulation" {
  metadata {
    name      = "antropy-simulation"
    namespace = kubernetes_namespace_v1.antropy.metadata[0].name
    labels = {
      "app.kubernetes.io/name"    = "antropy-simulation"
      "app.kubernetes.io/part-of" = "antropy"
    }
  }

  spec {
    # Project on hold: deployed consistently to K3s but left scaled off
    # (0 replicas). Set replicas = 1 and BIOTROPY_DISABLED = "false" to resume.
    replicas = 0

    strategy {
      type = "Recreate"
    }

    selector {
      match_labels = {
        "app.kubernetes.io/name" = "antropy-simulation"
      }
    }

    template {
      metadata {
        labels = {
          "app.kubernetes.io/name"    = "antropy-simulation"
          "app.kubernetes.io/part-of" = "antropy"
        }
      }

      spec {
        priority_class_name              = "apps-batch"
        host_network                     = true
        dns_policy                       = "ClusterFirstWithHostNet"
        termination_grace_period_seconds = 120

        container {
          name              = "simulation"
          image             = "ghcr.io/chris-arsenault/antropy:${var.image_tag}"
          image_pull_policy = "Always"

          security_context {
            read_only_root_filesystem  = true
            allow_privilege_escalation = false
            capabilities {
              drop = ["ALL"]
            }
          }

          port {
            name           = "http"
            container_port = 8095
            protocol       = "TCP"
          }

          env {
            name  = "BIOTROPY_DISABLED"
            value = "true"
          }
          env {
            name  = "BIOTROPY_STATE_DIR"
            value = "/data"
          }
          env {
            name  = "BIOTROPY_STATE_BYTES"
            value = "4294967296"
          }
          env {
            name  = "BIOTROPY_AUTOSAVE_SECONDS"
            value = "1800"
          }
          env {
            name  = "BIOTROPY_THREADS"
            value = "16"
          }
          env {
            name  = "BIOTROPY_BIND"
            value = "0.0.0.0:8095"
          }
          env {
            name  = "BIOTROPY_SEED"
            value = "27"
          }
          env {
            name  = "BIOTROPY_ORIGINS"
            value = "https://biotropy.ahara.io"
          }
          env {
            name = "BIOTROPY_OPERATOR_TOKEN"
            value_from {
              secret_key_ref {
                name = kubernetes_secret_v1.operator_token.metadata[0].name
                key  = "BIOTROPY_OPERATOR_TOKEN"
              }
            }
          }

          volume_mount {
            name       = "state"
            mount_path = "/data"
          }

          readiness_probe {
            http_get {
              path = "/health"
              port = 8095
            }
            initial_delay_seconds = 10
            period_seconds        = 15
            timeout_seconds       = 5
          }

          liveness_probe {
            http_get {
              path = "/health"
              port = 8095
            }
            initial_delay_seconds = 60
            period_seconds        = 30
            timeout_seconds       = 5
          }

          resources {
            requests = {
              cpu    = "1"
              memory = "2Gi"
            }
            limits = {
              cpu    = "18"
              memory = "16Gi"
            }
          }
        }

        volume {
          name = "state"
          persistent_volume_claim {
            claim_name = kubernetes_persistent_volume_claim_v1.state.metadata[0].name
          }
        }
      }
    }
  }
}
