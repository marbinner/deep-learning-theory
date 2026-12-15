---
type: paper
title: "Hallucination, monofacts, and miscalibration: An empirical investigation"
authors: ["Miranda Muqing Miao", "Michael Kearns"]
year: 2026
venue: "Proceedings of the National Academy of Sciences 123(8)"
doi: 10.1073/pnas.2533582123
arxiv: "2502.08666"
summary: Measures the monofact-hallucination-miscalibration relationship of Kalai and Vempala 2024, proves a bound with bin-wise KL divergence in place of miscalibration, and shows that upweighting a few training examples lowers hallucination.
review: draft
---

## What it shows

> [!notation]
> - $\delta$ — the confidence level of the bound: the inequality holds with probability at least $1-\delta$ over the draw of the training sample.
> - $\kappa$ — the number of probability bins of the empirical bound; the source writes it `b`.

- **An empirical analogue of the hallucination bound** (Section 1.2, Theorem 2): with probability at least $1-\delta$ over the training sample, the hallucination rate is at least the monofact rate minus the square root of half the bin-wise KL divergence between the empirical frequency of true statements and the model's mass in each probability bin, minus two further terms, $3\mathrm{e}^{-m}/\delta$ and $\sqrt{6\log(12/\delta)/n}$, and minus a sampling term of order $\sqrt{\kappa/n}$ in the number of bins; the bound uses no knowledge of the true distribution.
- **The monofact-hallucination relationship, observed** (Section 3.1, Figure 2): in bigram models trained on Pareto-sampled movie six-tuples, the hallucination rate rises roughly linearly in the monofact rate, from about $0\%$ to about $50\%$ as the monofact share grows from $0\%$ to $100\%$; in fine-tuned T5 and GPT-2 models trained on synthetic biographies, lower monofact rates give faster convergence and less hallucination.
- **Miscalibration injection lowers hallucination** (Sections 3.2 and 5, Figures 4 and 6): duplicating a small share of the training examples during fine-tuning raises miscalibration and reduces the hallucination rate by up to about $40\%$ in six of eight configurations at $p<0.01$, with the timing that helps depending on the architecture: last stage for the encoder-decoder T5 models, first stage for the decoder-only GPT-2 models.
- **The scope of the intervention** (Sections 6 and 7): the paper lists as limitations the bias towards upweighted facts, that the experiments are on structured biographical facts, and that duplication may harm systematic generalization; in Section 6 it says whether targeted upweighting of monofacts works better is future work.

## Limits

- The n-gram experiments are on six-tuples sampled from a Pareto multiset, and the SFT experiments on template biographies of seven attributes; the paper says generalization to other domains and fact types remains to be established.
- The relationship among monofact rate, miscalibration and hallucination is treated qualitatively: the paper reports that treating the Kalai-Vempala bound as an equality with fitted coefficients fails, the coefficients fluctuating across model classes, capacities and data.
- Published in PNAS on 2026-02-19; the arXiv version studied here is the preprint of 2025-02-11, latest revision 2026-03-03.
