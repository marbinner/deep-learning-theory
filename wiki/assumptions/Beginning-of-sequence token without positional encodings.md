---
type: assumption
summary: The transformer uses no positional encodings except for a beginning-of-sequence symbol at the start of the input.
axis: architecture
source: "[[merrill2025little]]"
locator: "Section 2, Positional Encodings"
architectures: ["[[Transformers]]"]
review: draft
---

The transformer is given no positional encoding of token indices, but its input begins with a special beginning-of-sequence (BoS) symbol. The source notes that its constructions extend to any positional encoding as long as either BoS is present or the first token's positional encoding is linearly separable from all other positional encodings.

```quote
We will assume no positional encodings (Kazemnejad et al., 2023), but that there is a beginning of sequence (BoS) symbol at the start. As described by Merrill and Sabharwal (2024), our constructions will generalize to any positional encoding as long as either BoS is provided or the first token’s positional encoding is linearly separable from all other positional encodings.
```

## Remarks

- The beginning-of-sequence token supplies a reference point from which positions can be computed internally, while no position is supplied as input to the embedding.
- The source's universal transformer definition allows a positional encoding function $\pi$; under this assumption $\pi$ is absent except for the BoS distinction (Section 2 and Definition 1).
