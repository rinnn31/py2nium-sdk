class Py2niumError(Exception):
    """Base class for all SDK exceptions"""

class ProtocolError(Py2niumError):
    pass

class TransportError(Py2niumError):
    pass