---
type: paper
title: "Dual Operating Modes of In-Context Learning"
authors: [Ziqian Lin, Kangwook Lee]
year: 2024
venue: "International Conference on Machine Learning (ICML) 2024"
arxiv: "2402.18819"
summary: Models in-context learning as task retrieval or task learning in a Gaussian mixture pretraining model and predicts a bounded efficacy of random-label in-context learning as demonstrations grow.
review: draft
---

## What it shows

- Proposes a probabilistic pretraining model in which a task is a noisy linear regression whose latent vector and input mean come from one of finitely many Gaussian mixture components, and derives the posterior of an optimally pretrained next-token predictor (Assumptions 1 and 2, Section 3; Lemma 4.1).
- Describes task retrieval as dominance of component re-weighting and task learning as dominance of component shifting (Section 4.5), and argues in the Introduction, under some mild assumptions, that re-weighting dominates with few in-context examples and shifting with many (lines 87-88).
- Predicts that in-context learning with biased or random labels has bounded efficacy: retrieves a pretraining task at small numbers of examples and then starts fitting the provided labels as their number grows (Section 6, Theorem 6.1 and Lemma 6.2).
- Reports that in GPT-4 on biased addition, where examples follow a different rule from the pretraining addition rule, error falls up to two examples and rises afterwards (Section 6.2, Table 1), and that on five classification datasets the error of in-context learning with random labels rises at larger numbers of examples in Mistral 7B, Mixtral 8x7B, Llama 2 13B and 70B, and GPT-4 (Section 6.3 and Appendix F, Figure 6).

## Limits

- The theoretical model assumes linear regression tasks from a Gaussian mixture and noiseless in-context labels; the paper names the gap to nonlinear and categorical language tasks as a limitation (Section 7).
- The empirical bounded-efficacy curves are reported in Figure 6 and Appendix F, and the paper attributes the apparent conflict with Min et al. (2022) to the small number of examples, at most 32, in that study (Section 6.3).
- The empirical extension uses five classification datasets from Min et al. (2022) and selected models with long context windows (Appendix F).
