---
type: paper
title: "Reasoning with Latent Thoughts: On the Power of Looped Transformers"
authors: ["Nikunj Saunshi", "Nishanth Dikkala", "Zhiyuan Li", "Sanjiv Kumar", "Sashank J. Reddi"]
year: 2025
venue: "International Conference on Learning Representations (ICLR 2025)"
arxiv: "2502.17416"
summary: Trains k-layer transformers looped L times on reasoning tasks and 1B-scale language modeling, and proves that looping matches iso-flop non-looped models on reasoning while using fewer parameters.
review: draft
---

## What it shows

- Defines the $(k \otimes L)$ notation for a $k$-layer model looped $L$ times and reports that, on $n$-ary addition, $p$-hop induction and synthetic grade-school math problems, a depth-$k$ model looped $L$ times nearly matches the iso-flop depth-$kL$ non-looped baseline with $L$ times fewer parameters and far outperforms the iso-param depth-$k$ model (Section 2, Tables 1–2).
- Trains 1B-parameter models on 250B tokens of the Pile and reports that looped models have worse perplexity than the iso-flop baseline but a much smaller gap on tasks that require reasoning, with accuracy scaling logarithmically with the effective depth (Section 3, Table 3).
- Proves that a 1-layer transformer looped $\lceil \log_2 n \rceil$ times computes the composition of $n$ elements of any finite group (Theorem 5.1), that a non-looped transformer with $R$ distinct layers is simulated by a looped transformer with $d + R + 2$ embedding size (Theorem 5.2), and that a looped transformer with $L + O(1)$ layers simulates $L$ steps of chain-of-thought of a non-looped transformer (Theorem 5.4).
- Proposes a regularization that encourages layers to be more similar to each other and reports that it inherits the inductive bias of looped models towards reasoning without affecting perplexity (Section 4).

## Limits

The theory covers group composition, the simulation of non-looped models with few distinct layers and chain-of-thought; it does not cover the language-modeling experiments, whose models are trained on the Pile and evaluated on few-shot benchmarks. The experiments use a 24-layer 1B model trained on 250B tokens, so the reasoning findings are at that scale, and the paper itself says "reasoning" is not well-defined and lists problems that intuitively require it. The chain-of-thought simulation theorem keeps the input length fixed and adds $O(\log(n+m))$ embedding dimension, so it is a simulation at matched size, not an efficiency gain.