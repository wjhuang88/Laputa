#!/bin/sh
# Versioned executable: preserve the decoder's stderr and nonzero exit contract.
echo 'fixture decode failure' >&2
exit 7
