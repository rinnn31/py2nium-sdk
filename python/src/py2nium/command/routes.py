from dataclasses import dataclass
from typing import Literal
from urllib.parse import quote

@dataclass(frozen=True, slots=True)
class Route:
    method: Literal['GET', 'POST']
    template: str

    def get_path(self, *params: str) -> str:
        parts = self.template.split("/")
        expected = sum(part.startswith(":") for part in parts)
        if len(params) != expected:
            raise ValueError(f"{self.template} needs {expected} parameters, got {len(params)}")

        values = iter(params)
        path = "/".join(
            quote(next(values), safe="") if part.startswith(":") else part for part in parts
        )
        return path
