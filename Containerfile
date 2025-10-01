FROM denoland/deno:alpine-2.5.2 AS bundler

WORKDIR /app

COPY /jsPlus /app/

RUN deno bundle \
	--platform=browser \
	--format=esm \
	--minify \
	--output /app/jsPlus.min.js \
	/app/jsPlus.js
