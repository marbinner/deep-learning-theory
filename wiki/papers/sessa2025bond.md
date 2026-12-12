---
type: paper
title: "BOND: Aligning LLMs with Best-of-N Distillation"
authors: [Pier Giuseppe Sessa, Robert Dadashi, Léonard Hussenot, Johan Ferret, Nino Vieillard, Alexandre Ramé, Bobak Shariari, Sarah Perrin, Abe Friesen, Geoffrey Cideron, Sertan Girgin, Piotr Stanczyk, Andrea Michi, Danila Sinopalnikov, Sabela Ramos, Amélie Héliou, Aliaksei Severyn, Matt Hoffman, Nikola Momchev, Olivier Bachem]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2407.14622"
summary: Derives the exact distribution that Best-of-N sampling induces over generations, and distills it into a policy by matching divergences to it (BOND, and J-BOND with the Jeffreys divergence and a moving anchor).
review: draft
---

> [!notation]
> - $N$ — the number of generations sampled in Best-of-N sampling.

## What it shows

- Derives the probability that a generation is the output of Best-of-N sampling, as the reference distribution reweighted by the probability that the other sampled generations are not better, times a correction factor bounded between $1$ and $N$, the number of generations sampled (Theorem 1).
- Shows that this distribution coincides with the solution of the standard KL-regularized RLHF objective with a specific reward, the log quantile of the generation's reward plus the correction term, and regularization strength $1/(N-1)$: Best-of-N corresponds to optimizing the expected log reward quantile (Section 3.3).
- Introduces BOND, which fine-tunes a policy by minimizing a divergence to the Best-of-N distribution, and J-BOND, which uses the Jeffreys divergence between forward and backward KL, an exponential-moving-average anchor, iterative Best-of-2 distillation, and an extra KL regularization term (Sections 4 and 5).
- Reports on XSum summarization with T5 models and on Gemma 2B and 7B instruction tuning that J-BOND gives a better reward-KL trade-off than REINFORCE with KL regularization at any of four tested strengths (Sections 4.2, 6).

## Limits

The paper has one theorem (Theorem 1, an exact computation over discrete token sequences under the assumption that the reward induces a strict ordering), and everything else is a method and its measurements. Its experiments compare reward and KL curves and trade-offs during training, and the paper claims downstream gains — "improving results on several benchmarks" and a side-by-side win against Mistral 7B v0.2 Instruct, from the Gemma 2024 report it cites — rather than a benchmark sweep of its own. The claim that Best-of-N was introduced by Stiennon et al. 2020 is the paper's attribution (Section 7); that paper is not cited here.
