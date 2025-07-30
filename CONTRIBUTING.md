# Contributing to bcomp

Thank you for considering contributing to bcomp! Please follow these guidelines to help us maintain a high-quality project.

## How to Contribute

1. **Create a new branch** from `main` for your changes.
    - Development branches must be named `dev/{branch-name}`.
    - Bug fix branches must be named `bug/{branch-name}`.
2. **All changes must be submitted through Pull Requests (PRs)**. Direct pushes to `main` are not allowed.
    - PRs need at least one reviewer before they can be merged to main
3. **Describe your changes** clearly in your pull request.
4. **Write clear, concise commit messages**.
5. **Test your code** before submitting.
6. **Follow the code style** used in the project.

## Developing

If working in some part of the proejct, and you complete something that has been unimplemented, please remove the compiler directive #[warn(dead_code)] associated with the code you just created. 

Additionally, please be sure to add unit tests to all new parts of the code you have developed! If these are not added the PR will not be approved. If you are reviewing code please be sure to not approve code without sufficient unit test coverage.

## Running LLVM IR

To work with LLVM IR, you need to have LLVM installed:

- On Ubuntu/Debian:  
    `sudo apt-get install llvm`
- On macOS (with Homebrew):  
    `brew install llvm`
- For other platforms, see the [LLVM download page](https://llvm.org/).

Ideally we are using llvm 18, so we can only guarantee operation with this version.

### How to Run LLVM IR

1. **Save your LLVM IR code** to a file, for example: `example.ll`.
2. **Use the `lli` tool** to execute the IR:
    ```
    lli example.ll
    ```
   This will interpret and run the LLVM IR file directly.
3. **Alternatively, compile IR to native code** using `llc` and `clang`:
    ```
    llc example.ll -o example.s         # Generate assembly
    clang example.s -o example_binary   # Compile to executable
    ./example_binary                    # Run the executable
    ```

For more details, refer to the [LLVM documentation](https://llvm.org/docs/CommandGuide/).`

## Publishing New Image to Dockerhub

By default, with any changes to the dockerfile, once they have been merged to main, they will automatically be published to dockerhub using the commands:

- `docker build -t ngraf3/rust1.88-llvm18:latest .`
- `docker push ngraf3/rust1.88-llvm18:latest`

## Reporting Issues

- Use the issue tracker to report bugs or request features.
- Provide as much detail as possible.

