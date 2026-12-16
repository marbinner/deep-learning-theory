---
type: assumption
summary: Every weight of the network is binary, taking values in plus or minus one.
axis: architecture
source: "[[pakman2026revisiting]]"
locator: "Section 3"
review: draft
---

Every parameter of the network is a binary weight taking one of the values $+1$ and $-1$, so a network with $N$ parameters is one of $2^N$ possible weight configurations.

> [!notation]
> - $N$ — the number of binary parameters of the network.

```quote
Let us consider a neural network with $N$ binary parameters. The values of $g(A,Q)$ provide a partition of the $2^{N}$ possible networks, i.e., $2^{N}=\sum_{A,Q}g(A,Q)$.
```

## Remarks

- The source uses three convolutional architectures with binary weights on MNIST and Fashion-MNIST (Table 1).
- The resulting networks are [[Convolutional networks|convolutional networks]]; the shared condition fixes the discrete weight space.
