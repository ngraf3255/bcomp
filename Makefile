IMAGE_NAME = ngraf3/rust1.88-llvm19:latest
CONTAINER_NAME = bcomp-test-container

.PHONY: build-image test clean

build-image:
	docker build -t $(IMAGE_NAME) .

test: build-image
	docker run --rm -v $(PWD):/app -w /app $(IMAGE_NAME) cargo test

clean:
	docker rmi $(IMAGE_NAME) || true