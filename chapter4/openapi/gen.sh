java -jar openapi-generator-cli.jar generate \
  -i ./spec.yaml \
  -g rust-axum \
  -o ../api