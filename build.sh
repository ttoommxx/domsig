podman build -t build-jsplus .
podman create --name cont-jsplus build-jsplus
podman cp cont-jsplus:/app/jsPlus.min.js .
podman rm cont-jsplus