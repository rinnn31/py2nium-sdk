from typing import Literal
import json

from py2nium.command.handler import CommandHandler
from py2nium.command.types import CommandInfo, require, optional
from py2nium.common.version import is_support, get_support_version_range
from py2nium.common.errors import (
    MismatchApiVersionError, 
    ProtocolError, 
    InvalidInputError, 
    PathNotFoundError, 
    ServerError,
    Py2niumError
)

class CommandExecutor:
    def __init__(self, handler: CommandHandler):
        self._handler = handler

    def close(self):
        self._handler.close()

    def execute_command(self, path: str, method: Literal['GET', 'POST'], data: object | None = None) -> object:
        command = CommandInfo(method, path, data)
        response = self._handler.handle(command)

        server_api_version = response.headers.get('x-api-version')
        if not is_support(server_api_version):
            min_ver, max_ver = get_support_version_range()
            raise MismatchApiVersionError(server_api_version, min_ver, max_ver)

        body = None
        try:
            body = json.loads(response.body)
        except:
            raise ProtocolError("Invalid JSON data")
        
        if not isinstance(body, dict):
            raise ProtocolError("Invalid JSON data")

        success = require(body, 'success', bool)
        if success:
            return body.get('data')
        else:
            error = require(body, 'error', dict)
            error_type = require(error, 'errorType', str)
            error_message = require(error, 'errorMessage', str)
            metadata = optional(error, 'metadata', dict)

            if response.status == 400:
                raise InvalidInputError(error_message)
            elif response.status == 404:
                raise PathNotFoundError(error_message)
            elif response.status == 500:
                raise ServerError(
                    error_type,
                    error_message,
                    metadata
                )
            else:
                raise Py2niumError("Invalid status code")
        
