---
type: definition
kind: quantity
summary: The number of heads times the embedding dimension times the bits of precision, which bounds the information that one attention layer can bring to one position.
source: "[[ma2026transformers]]"
locator: "Section 3.1, Definition 3.1 and Size measure"
architectures: ["[[Transformers]]"]
review: draft
---

The **representation size** of an attention layer with $J$ heads, embedding dimension $d_{\mathrm{emb}}$ and $q$ bits for each number is $J\,d_{\mathrm{emb}}\,q$. It is the number of bits that the layer can deliver to a single position.

```quote
we quantify a transformer layer by $Hdp$, the number of heads times the embedding dimension times the precision, and call this its representation size [...] It is the number of bits that one layer of attention can deliver to a single position
```

> [!notation]
> - $J$ — the number of heads of the layer.
> - $d_{\mathrm{emb}}$ — the embedding dimension: the length of the vector at a position.
> - $q$ — the bits of precision of each number.

## Remarks

- It is not the number of parameters and not the running time. The weight matrices have of order $d_{\mathrm{emb}}^2$ entries, whatever the representation size.
- The source writes `Hdp`.
