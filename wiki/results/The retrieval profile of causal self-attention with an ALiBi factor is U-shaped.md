---
type: result
summary: In a causal self-attention dynamics on a circle with an ALiBi factor and uniform initial tokens, the leading correction to the retrieval profile is U-shaped in the source position.
rigor: proved
kind: theorem
provenance: published
source: "[[duerinckx2026kinetic]]"
locator: "Theorem 1.3"
assumes: ["[[Causal self-attention flow of tokens on a circle with an ALiBi factor]]", "[[Independent uniformly distributed token positions on a circle]]", "[[Retrieval of a source token by causal self-attention dynamics]]", "[[Number of tokens tending to infinity]]"]
independent-of: [initialization, objective, algorithm]
shows: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In the [[Causal self-attention flow of tokens on a circle with an ALiBi factor|causal self-attention dynamics of tokens on a circle with an ALiBi factor]], with [[Independent uniformly distributed token positions on a circle|independent uniformly distributed initial token positions]], positive ALiBi scale $\gamma$ and the paper's explicit small-time condition, the [[Retrieval of a source token by causal self-attention dynamics|soft accuracy of retrieving a source token]] has a leading correction of order $1/N$ as the number of tokens $N$ tends to infinity. As a function of the normalized source position $\sigma_0\in(0,1]$, that leading correction diverges as $\sigma_0$ approaches the start, has positive derivative at the final position, and has a unique global minimum in the interior, so the retrieval profile is U-shaped. The source attributes primacy to cumulative causal amplification of early positions and recency to the positional bias, and proves that the interior minimum arises from their interaction: neither mechanism alone predicts its existence, location or uniqueness. The position dependence is absent at mean-field order and first appears through cross-correlations of order $O(N^{-1})$.

```quote
We show that this quantity is indeed $\mathsf{U}$-shaped, thus yielding a rigorous explanation of the empirically observed lost-in-the-middle phenomenon; see also Figure 2. [...] The two sides of the $\mathsf{U}$-shaped profile originate from distinct features of the correlation dynamics. Primacy results from the cumulative causal amplification of early source positions through the triangular interaction structure, whereas recency is produced by the positional bias, which directly favors sources close to the output. [...] While these two tendencies are already suggested by the causal and positional structure of the model, their quantitative competition is not: in particular, neither mechanism alone predicts the existence, location, or uniqueness of an interior minimum. These features emerge from the leading correlation dynamics, encoded here by the Volterra–Hardy equation (1.23).
```

> [!notation]
> - $N$ — the number of tokens in the sequence.
> - $\gamma$ — the scale of the ALiBi positional factor, the source's `\lambda`.
> - $\sigma_0$ — the normalized source position in $(0,1]$, with source index $\lceil\sigma_0 N\rceil$.

## Proof

The source proves the result in Section 6 of [[duerinckx2026kinetic]], from the correlation expansion of Theorem 1.2 and the closed-form Volterra–Hardy kernel of Lemma 1.4. The small-time condition is Eq. (1.26). The theorem's leading correction is shown to diverge as $\sigma_0\downarrow 0$, to have positive derivative at $1$, and to have a unique interior global minimum.

## Remarks

The theorem is for a one-dimensional toy model of causal self-attention with identity query, key and value maps, a cosine interaction kernel and a scalar ALiBi positional factor; it is not a trained language model and the tokens are independent uniform draws, not relevant and distracting documents. The result attributes the U-shape to the interaction of causal amplification and a positional bias rather than to positional bias alone, and it explicitly says neither mechanism alone predicts the interior minimum. It therefore gives a rigorous special-model explanation of a U-shaped retrieval profile, but it does not support the conjecture's claim that positional attention bias dominates attention to a relevant document in the middle, and it does not contradict the conjecture either.
