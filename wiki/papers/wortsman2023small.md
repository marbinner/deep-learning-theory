---
type: paper
title: "Small-scale proxies for large-scale Transformer training instabilities"
authors: [Mitchell Wortsman, Peter J. Liu, Lechao Xiao, Katie Everett, Alex Alemi, Ben Adlam, John D. Co-Reyes, Izzeddin Gur, Abhishek Kumar, Roman Novak, Jeffrey Pennington, Jascha Sohl-Dickstein, Kelvin Xu, Jaehoon Lee, Justin Gilmer, Simon Kornblith]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2309.14322"
summary: Reproduces two instabilities of large Transformer training in small models at high learning rates, measures how interventions change the sensitivity of the loss to the learning rate, and predicts an instability from activation norms.
review: draft
---

## What it shows

- Two instabilities reported at large scale also appear in small decoder-only Transformers trained on C4 when the learning rate is high: the growth of the attention logits, which collapses the attention weights towards one-hot vectors, and the divergence of the output logits from the log probabilities. The paper says it studies instabilities that lead to slow divergence and not loss spikes.
- The attention logit growth appears without qk-layernorm and is mitigated by it: with qk-layernorm the paper trains a 1.2B-parameter model at learning rate 0.3, and the maximum attention logit above which all runs diverge is about $10^4$, which the paper predicts from a quadratic fit across model sizes and confirms on a 4.8B-parameter model.
- The output logit divergence occurs towards the end of training in models without weight decay, at any scale the paper tests, and is resolved by the z-loss that penalizes the square of the log partition function; weight decay also mitigates it for the larger models.
- Longer warm-up reduces the sensitivity of the final loss to the learning rate, most clearly for the larger models, which are unstable at learning rate 0.3 without it.
- Parameterizing weight decay independently of the learning rate, as Loshchilov and Hutter recommend, reduces the learning rate sensitivity; the default implementations in PyTorch and Optax scale both terms by the learning rate.
- Scaling depth increases the learning rate sensitivity faster than scaling width.
- The gradient root mean square decreases with model size and with learning rate and approaches the default AdamW epsilon of $10^{-8}$ at the largest scale, so that the updates become too small; lowering the epsilon to $10^{-15}$ improves the loss of a 4.8B-parameter model at learning rate 0.3, and raising it to $10^{-6}$ makes the loss diverge.

## Limits

- The experiments are decoder-only Transformers on C4 up to 4.8B parameters, trained with AdamW, qk-layernorm and z-loss in the default configuration; the paper reports single runs for the extrapolation to 4.8B parameters and does not repeat them.
- The paper measures learning rate sensitivity as a summary of learning rate against loss curves; it says this is not meaningful when an intervention changes the meaning of the learning rate.
- The instabilities studied are those that lead to slow divergence; the paper does not reproduce fast loss spikes at small scale, and it points to the edge of stability and adaptive edge of stability for an account of them.
- The prediction of the attention logit instability rests on a quadratic fit of the maximum attention logit against model size at a single step and a single block.
