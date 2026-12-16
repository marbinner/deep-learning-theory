---
type: result
summary: In frozen Llama 2 7B, switching two neighbouring middle layers changes Open-LAMBADA performance little, except at the first and last few layers, and skipping early layers has a catastrophic effect.
rigor: empirical
provenance: published
source: "[[sun2024transformer]]"
locator: "Section 3.1 and Figure 2"
assumes: ["[[Llama 2 7B]]", "[[Initialization from a pretrained language model]]"]
unreported: [data, target, objective, algorithm, regime]
shows: ["[[Layer redundancy]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

In frozen [[Llama 2 7B]], switching two neighbouring middle layers changes Open-LAMBADA performance little; the first and last few layers are the exception, and skipping early layers has a catastrophic effect. The source reports this in Figure 2 of Section 3.1.

```quote
To answer whether different layers have a shared representation space, we test whether transformers are robust to skipping specific layers or switching the order of neighboring layers. For example, in Llama2-7B, layer 6 normally expects the output from layer 5. Would layer 6 behave catastrophically if it were given layer 4’s output instead? In Figure 2, we see that, with the important exception of the first and last few layers, Llama2-7B’s layers are fairly robust to skipping or even switching layers (e.g., feeding layer 4’s output to layer 6, then sending layer 6’s output to layer 5, then to layer 7). Figure 2: Results for Open-LAMBADA from skipping layer $N$ (blue), and from switching layer $N$ with $N+1$ (green) of Llama2-7B. Skipping early layers has a catastrophic effect, while the model is much more robust to skipping middle layers.
```

## Method

Empirical. The model is the frozen pretrained Llama2-7B checkpoint with 32 layers. For a middle layer `N`, the source switches layer `N` with layer `N+1`: layer `N+1` receives the output of layer `N-1` and layer `N` receives the output of layer `N+1`, after which the rest of the stack runs in the normal order. Performance is measured on Open-LAMBADA, with skipping layer `N` as the comparison curve. The source reports little change in the middle layers; the first and last few layers are the exception, and skipping early layers has a catastrophic effect.

## Remarks

- The experiment is on one model, Llama2-7B, and reports Open-LAMBADA in Figure 2; the paper says its broader experiments on skipping and switching cover several benchmarks.
- The model is frozen; no fine-tuning is used.
