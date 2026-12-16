---
type: result
summary: For every tested pair of transformer layers, swapping the two layers changes the next-token distribution no more than replacing one layer's weights with the other's.
rigor: empirical
provenance: published
source: "[[garcia2026swap]]"
locator: "Section 3.1, Remark 2"
assumes: ["[[GPT-2]]", "[[Pythia]]", "[[Qwen3-8B]]", "[[Llama 3.1 8B]]", "[[Mistral 7B]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Initialization from a pretrained language model]]"]
unreported: [data, algorithm, regime]
shows: ["[[Layer redundancy]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

For every tested pair of layers in the pretrained transformer language models GPT-2, Pythia, Qwen3-8B, Llama-3.1-8B and Mistral-7B of [[garcia2026swap]], the swap-KL distance of exchanging the two layers' positions is at most the swap-KL distance of replacing one layer's weights with the other's. The paper says interchange tests layer order, since both layers still run, whereas replacement eliminates one layer, so the perturbation is structurally less disruptive.

```quote
Empirically, we observe $d_{\text{interchange}}(i,j)\leq d_{\text{repl}}(i,j)$ across all tested model-pair combinations; Remark 2 provides an illustrative analysis under simplifying assumptions. [...] Across all tested model-pair combinations, $d_{\text{interchange}}(i,j)\leq d_{\text{repl}}(i,j)$. This holds because interchange tests layer order (both layers still execute), not layer equivalence (which eliminates one); the perturbation is structurally less disruptive.
```

## Method

Empirical. The two protocols are output-grounded swap-KL distances over a prompt set: replacement overwrites the weights of layer $i$ with those of layer $j$ (and takes the maximum over the two directions) and measures the KL divergence of the model's next-token distribution from the original; interchange exchanges the weights of layers $i$ and $j$, so each still runs once at the other's depth, and measures the same KL divergence. The paper computes both on GPT-2-Medium (24 layers, all 276 pairs), Pythia-410M and Pythia-1.4B, Qwen3-8B, Llama-3.1-8B and Mistral-7B-v0.1. It reports that interchange is at most replacement across all tested model-pair combinations.

## Remarks

- The statement is an inequality of the two distances, not a claim that they agree: the paper reports that the gap is negligible for models with absolute positional embeddings and largest for deep well-trained RoPE models, and that the two protocols can select different layers to prune.
- The paper says its claims are empirical and that swap-KL is an approximation over a finite prompt set, not a formal guarantee.
