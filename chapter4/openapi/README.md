# How to generate OpenAPI

1. Download the latest version of the [OpenAPI Generator](https://repo1.maven.org/maven2/org/openapitools/openapi-generator-cli/7.17.0/openapi-generator-cli-7.17.0.jar)
2. rename the file to `openapi-generator-cli.jar`
3. run gen.sh on Linux, Mac Os or `java -jar openapi-generator-cli.jar generate -i spec.yaml -g rust-axum -o ..\api` on Windows
4. check the generated code `../api` folder
5. That is the starting point to create a userstory and useAI pair programming to implement the API. At this step there is one issue – the huge size of the generated code. There is a hint in the final code, try your best how to do manual intervention here.
   The `spec.yaml` file is the OpenAPI specification file with selected only two endpoints for demo purposes. `spec.yaml` available only in a bonus bundle in Chapter 7