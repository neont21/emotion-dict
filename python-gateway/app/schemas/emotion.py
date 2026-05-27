from pydantic import BaseModel
from typing import List

class VectorSearchReq(BaseModel):
    target_vector: List[float]
    limit: int = 500

class TaxonomySearchReq(BaseModel):
    path_query: str
    limit: int = 500

class TextSearchReq(BaseModel):
    query: str
    limit: int = 500