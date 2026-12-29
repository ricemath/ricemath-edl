"""The wheel holds a C library, so it is not a pure wheel: it gets a platform tag."""
from setuptools import Distribution, setup


class BinaryDistribution(Distribution):
    def has_ext_modules(self) -> bool:  # noqa
        return True


setup(distclass=BinaryDistribution)
