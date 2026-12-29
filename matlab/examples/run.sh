#!/bin/sh
# Run example.m: sh matlab/examples/run.sh <folder of the built MEX file>
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
mex="$(cd "$1" && pwd)"
exec octave-cli --no-gui --norc --eval "addpath('$mex'); addpath('$here/..'); source('$here/example.m')"
