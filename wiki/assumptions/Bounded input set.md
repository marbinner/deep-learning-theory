---
type: assumption
axis: data
summary: The input set on which the adapted network is to match the target is bounded.
source: "[[zeng2024expressive]]"
locator: "Section 3.1"
review: draft
---

The input space $\mathcal{X}$ on which the adapted network is to equal the target is bounded. The paper uses the bound to choose bias vectors large enough that, in each block of frozen layers, every rectified linear unit except the block's last is active on all of $\mathcal{X}$; the block's last rectified linear unit is kept and matched to the corresponding target layer. For a one-layer target, which is the case the paper proves first, this is the first $L - 1$ layers of the adapted network.

```quote
Furthermore, in this section, we let the input space ${\mathcal{X}}\in{\mathbb{R}}^{D\times D}$ be bounded.
```

> [!notation]
> - $\bar L$ — the depth of the target network.

## Remarks

- The paper writes the input space as `\mathcal{X} \in \mathbb{R}^{D\times D}`; the condition that its argument uses is that the set is bounded.
- The condition is on the domain on which the two networks are compared, not on a distribution over it.
