---
type: assumption
summary: The parameters of the decoder transformer are drawn at random from a Gaussian initialization before any training, and the model has not been trained.
axis: initialization
source: "[[chowdhury2026lost]]"
locator: "Section 3.1 and Section 5"
review: draft
---

The parameters of the decoder transformer are drawn from a random Gaussian initialization and the network is measured before any training, at Step 0. In the analytical model, query and key vectors are drawn independently from an isotropic Gaussian, so their expected inner product is zero and the expected causal softmax is uniform over the past tokens; the empirical validation initializes the Qwen2-0.5B architecture with random Gaussian weights.

```quote
To empirically validate our continuous differential calculus against real, untrained decoder-only networks, we initialize a standard deep architecture (Qwen2-0.5B: $H=24$ layers, 896-dimension, SwiGLU, RMSNorm) with random Gaussian weights. We calculate the exact empirical Input-Output Jacobian norm across the sequence length $L=2048$, isolating the architectural biases prior to any data-dependent learning.
```

> [!notation]
> - $D$ — the number of layers of the transformer, the source's `H`.
> - $T$ — the sequence length at which the Jacobian is measured, the source's `L`.

## Remarks

The source also considers architectures with absolute positional encodings (GPT-2) and with rotary position embeddings, and finds the same U-shaped Jacobian at initialization. The theoretical derivation additionally assumes the score pathway is negligible at initialization and works in the continuous-length limit.
