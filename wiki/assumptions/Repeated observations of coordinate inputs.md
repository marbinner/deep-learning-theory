---
type: assumption
axis: data
summary: The test input is uniform on the coordinate vectors. The training design allows any positive total number of visits to those vectors.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

The test input is uniform on $e_1,\ldots,e_d$, the standard coordinate vectors of $\mathbb R^d$. Each training input is one of those vectors. Write $N_j$ for the number of visits to $e_j$, with $\sum_j N_j=n\ge1$. Counts may vanish. A **balanced** design has $N_j=k$ for each coordinate, so $n=kd$.

Results can condition on the full list of training inputs. When the inputs are sampled independently and uniformly, the counts are random. The test input is always an independent draw.

> [!notation]
> - $e_j$ — standard coordinate vector.
> - $N_j$ — number of training occurrences of the coordinate.
