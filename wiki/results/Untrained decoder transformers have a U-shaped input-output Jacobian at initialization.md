---
type: result
summary: An untrained 24-layer Qwen2-0.5B has a U-shaped input-output Jacobian at initialization matching the Cesàro-residual prediction, the same with and without RoPE, and pretraining preserves the macroscopic envelope.
rigor: empirical
provenance: published
source: "[[chowdhury2026lost]]"
locator: "Section 5 and Section 6, Figures 1–3"
assumes: ["[[Random Gaussian initialization of a decoder transformer]]", "[[NaturalQuestions multi-document sequences]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[AdamW]]"]
about: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

For an untrained 24-layer Qwen2-0.5B initialized with random Gaussian weights, the input-output Jacobian norm over sequences of 2,048 tokens is U-shaped in the input position, with a primacy tail near the start, a recency spike at the final token and a suppressed middle. The continuous equations of the theory match the empirical Jacobian with Spearman correlation 0.99 and Wasserstein distance 0.02, and GPT-2 architectures show the same shape. Removing rotary position embeddings from the untrained Qwen2 network gives essentially the same profile, with Spearman correlation 0.99 between the RoPE and no-RoPE configurations. A pretrained Qwen2-0.5B preserves the macroscopic U-shape and adds sharp localized spikes, including spikes aligned with 300-token document boundaries in chunked contexts; during the first 100 training steps the normalized depth of the middle valley does not decrease.

```quote
To rigorously evaluate the goodness-of-fit between our closed-form analytical theory (Eq. 5 and Eq. 6) and the empirical Step 0 Jacobian, we calculate the Spearman rank correlation and the Wasserstein distance. Our continuous equations achieve a Spearman correlation of $\rho=0.99$ and a Wasserstein distance of $\mathcal{W}=0.02$, confirming that our idealized Cesàro operator accurately captures the discrete network topology. [...] Crucially, empirical measurement of the Qwen2 Jacobian identically confirms this theory. Removing RoPE entirely from the 24-layer Qwen2 network at initialization produces an exact topological match to the fully-functional RoPE network (Spearman $\rho=0.99$ between RoPE and No-RoPE configurations): massive causal compounding at $x=0$, a dead zone in the middle, and a massive $\mathcal{O}(1)$ gradient teleportation spike via the residual connections at exactly $x=1$.
```

## Method

The empirical measurement computes the input-output Jacobian norm of Qwen2-0.5B across sequence length 2,048, averaged over 200 NaturalQuestions multi-document question answering sequences reformatted to 2,048 tokens. The pretrained comparison uses the same architecture pretrained on billions of tokens, with a chunked condition that concatenates 300-token excerpts from distinct documents and aligns boundaries at positions 0, 300, 600 and so on. The early-training check streams the NaturalQuestions validation set and buffers the first 60 examples, using examples 0–49 as the training pool and holding out examples 50–59; it trains a freshly initialized Qwen2-0.5B for 100 steps with AdamW (learning rate $5\times 10^{-4}$ decaying to $5\times 10^{-5}$ by a cosine schedule, weight decay 0.1, gradient clipping at 1.0, batch size 1), drawing a random contiguous 2,048-token window from a random training-pool sequence at each step and minimizing next-token cross-entropy, and measures the normalized Jacobian on 10 held-out sequences at each step. GPT-2 Small and Medium architectures are reported in Appendix H. The source does not report the data, objective or optimizer of the pretraining that produced the pretrained checkpoint.

## Remarks

The paper is explicit that the Jacobian norm is not claimed to measure retrieval accuracy, and this result measures the sensitivity of the final hidden state to input tokens rather than the attention on relevant and distracting documents. It therefore gives empirical support for an architectural U-shaped baseline at initialization and its persistence under pretraining, not evidence for or against the conjecture's relevance-competition mechanism. The measured pretrained spikes at document boundaries show that training adds content-dependent routing on top of the topological baseline.
