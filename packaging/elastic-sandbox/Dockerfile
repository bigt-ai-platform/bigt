FROM ubuntu:24.04
COPY bigt /usr/local/bin/bigt
RUN chmod 0555 /usr/local/bin/bigt && mkdir /workspace && chown 65532:65532 /workspace && chmod 700 /workspace && /usr/local/bin/bigt --version
USER 65532:65532
WORKDIR /workspace
