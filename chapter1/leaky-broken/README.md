leaky-broken

Small Maven Java project demonstrating GC/finalizer cleanup pitfalls and a simple `Main` example. The project is configured for Java 21.

Prerequisites
- JDK 21 installed and on your PATH
- Maven 3.8+ (3.9+ recommended)

Check versions
```
java -version
mvn -version
```

Build
- Compile (skip tests):
```
mvn -q -DskipTests package
```
- Clean build artifacts:
```
mvn clean
```

Run
This project uses the Maven Exec plugin. By default it runs the class configured in `pom.xml`.

- Run the default main class (currently `com.company.GcCleanupDemo`):
```
mvn -q -DskipTests exec:java
```
  This writes many lines to `output.log` and intentionally relies on GC finalization timing to show why it’s unsafe.

```console
mvn -q -DskipTests exec:java
[ERROR] Failed to execute goal org.codehaus.mojo:exec-maven-plugin:3.5.0:java (default-cli) on project my-java-app: An exception occurred while executing the Java class. output.log (Too many open files) -> [Help 1]
[ERROR] 
[ERROR] To see the full stack trace of the errors, re-run Maven with the -e switch.
[ERROR] Re-run Maven using the -X switch to enable full debug logging.
[ERROR] 
```