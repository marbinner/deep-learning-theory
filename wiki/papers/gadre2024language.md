---
type: paper
title: "Language models scale reliably with over-training and on downstream tasks"
authors: [Samir Yitzhak Gadre, Georgios Smyrnis, Vaishaal Shankar, Suchin Gururangan, Mitchell Wortsman, Rulin Shao, Jean Mercat, Alex Fang, Jeffrey Li, Sedrick Keh, Rui Xin, Marianna Nezhurina, Igor Vasiljevic, Jenia Jitsev, Luca Soldaini, Alexandros G. Dimakis, Gabriel Ilharco, Pang Wei Koh, Shuran Song, Thomas Kollar, Yair Carmon, Achal Dave, Reinhard Heckel, Niklas Muennighoff, Ludwig Schmidt]
year: 2024
venue: "The Thirteenth International Conference on Learning Representations (ICLR 2025), Poster; the arXiv version cited here is the 2024 preprint"
arxiv: "2403.08540"
summary: A testbed of 104 language models shows that the loss of overtrained models follows a power law in compute with an exponent that does not change with the amount of overtraining, and that average downstream error is a power law in perplexity.
review: draft
---

## What it shows

- A testbed of 104 transformer language models from 0.011B to 6.9B parameters, trained on C4, RedPajama and RefinedWeb at token multipliers `M` from 5 to 640, used to test whether scaling extrapolates into the overtrained regime (Sections 2 and 3).
- That the scaling exponent of the reducible loss against training compute stays roughly constant as the token multiplier grows, while the prefactor changes, giving parallel lines in log–log plots (Section 2.2, Figure 2); a reparameterization of the Chinchilla form at equal exponents, `L(C,M) = E + (aM^η + bM^−η) C^−η`, predicts exactly that, and holds even when the two exponents differ (Section 2.2, Eq. (4), Appendix B).
- That a scaling law fitted with 300 times less compute predicts the validation loss of a 1.4B-parameter model trained on 900B tokens — 32 times overtrained — to within 0.7 per cent relative error, and of a 6.9B compute-optimal model to within the same error (Section 4, Figure 1).
- That the average top-1 error over 17 downstream tasks follows a power law in the perplexity, `Err(PP) = ε − k·PP^−γ`, and that chaining it with the loss law predicts the average downstream error of the 6.9B model to within 0.05 per cent relative error using 20 times less compute; individual task predictions are much noisier (Section 2.3, Eq. (6), Section 4, Table 2).
- That the compute-optimal token multiplier may lie in a range rather than take a single value: multipliers other than 20 — such as 10, 40 and 80 — all give points near the frontier, while `M = 5` scaling is unreliable (Section 4, Figure 9); and that Chinchilla 70B was trained at `M = 20` while LLaMA-2 7B was trained at `M = 290` (Section 5).

## Limits

- One architecture family throughout — decoder-only transformers in the style of GPT-2 and LLaMA, trained with AdamW and a fixed set of hyperparameters tuned only near compute-optimality (`M = 20`); hyperparameters were not retuned at other multipliers (Sections 3.1 and 3.2, Appendix C).
- The downstream law is fitted and validated on the average over a 17-task subset chosen so that at least one small model beats chance by 10 points; per-task predictions are left to future work, and the paper says that predictions on out-of-distribution domains such as code have high relative error in many cases (Sections 3.4 and 4, Appendix F).
- The models reach at most 6.9B parameters and 640 tokens per parameter, and the paper says that validating the trends at larger runs is future work (Section 6).
- The reparameterization assumes the equal-exponent form of the Chinchilla law for its main statement, although Appendix B shows that the constant-exponent conclusion survives unequal exponents; the fitted form is not derived from a theory of why overtraining does not change the exponent.
- Post-training and fine-tuning are not considered: whether overtraining the base model pays off after post-training is left open (Section 6).
