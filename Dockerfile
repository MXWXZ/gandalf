FROM alpine:latest
ARG TARGETARCH

RUN addgroup gandalf
RUN adduser -D -H -s /sbin/nologin -G gandalf gandalf
COPY --chown=gandalf:gandalf release/$TARGETARCH /app
RUN chmod +x /app/gandalf

WORKDIR /app
USER gandalf
EXPOSE 8080
ENTRYPOINT ["./gandalf"]
CMD ["run"]