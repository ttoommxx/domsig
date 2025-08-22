FROM denoland/deno:alpine-2.4.5 AS bundler

WORKDIR /app

COPY /jsPlus.js /app/

RUN deno bundle \
    --platform=browser \
    --format=esm \
    --minify \
    --output /app/jsPlus.min.js \
    /app/jsPlus.js
