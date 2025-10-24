FROM ubuntu:latest
ARG TARGETARCH

RUN useradd -s /usr/sbin/nologin -r -c "Gandalf User" gandalf
COPY --chown=gandalf:gandalf release/$TARGETARCH /app
RUN chmod +x /app/gandalf

WORKDIR /app
USER gandalf
EXPOSE 8080
ENTRYPOINT ["./gandalf"]
CMD ["run"]