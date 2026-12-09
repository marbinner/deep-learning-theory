---
type: definition
kind: property
summary: A symmetric matrix is aligned with another when each eigenspace of the second is contained in an eigenspace of the first.
source: "[[maennel2020what]]"
locator: "Definition 1"
review: draft
---

Let $P$ and $Q$ be symmetric matrices on $\mathbb{R}^d$. **$P$ is aligned with $Q$** if each eigenspace of $Q$ is a subset of an eigenspace of $P$. When this holds, the eigenvalue of $P$ belonging to the eigenspace that contains an eigenspace $V$ of $Q$ is the eigenvalue of $P$ *corresponding* to $V$.

> [!notation]
> - $P$ — a symmetric matrix.
> - $Q$ — a symmetric matrix.
> - $V$ — an eigenspace of $Q$.

## Remarks

- If every eigenspace has dimension one, alignment means that $P$ and $Q$ share the same eigenvectors.
- The relation is not symmetric. Only scalar multiples of the identity matrix are aligned with the identity, while the identity is aligned with every symmetric matrix.