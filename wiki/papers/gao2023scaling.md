---
type: paper
title: "Scaling Laws for Reward Model Overoptimization"
authors: [Leo Gao, John Schulman, Jacob Hilton]
year: 2023
venue: "Proceedings of the 40th International Conference on Machine Learning (ICML 2023), PMLR 202"
arxiv: "2210.10760"
summary: Measures how the score under a gold reward model changes as a policy is optimized against a smaller proxy reward model, by reinforcement learning or best-of-n sampling, and fits scaling laws in the KL distance from the initial policy.
review: draft
---

## What it shows

- In a synthetic setup, a fixed 6B "gold" reward model plays the role of the humans and supplies the labels from which proxy reward models of 3M to 3B parameters are trained; the policy is optimized against the proxy by proximal policy optimization or by best-of-n sampling (Section 2 and Section 2.1).
- As the policy is optimized further, the **gold reward first rises and then falls** while the proxy reward continues to rise: the authors report this in the InstructGPT environment for both optimization methods and across the reward-model sizes they tried (Figure 1 and Section 3.2).
- The gold reward follows a different functional form for the two methods, as a function of the square root of the Kullback-Leibler divergence from the initial policy: a hump-shaped quadratic for best-of-$n$ and a hump-shaped form with a logarithmic term for reinforcement learning (Section 1 and Section 3.1).
- The coefficients scale smoothly with the number of proxy reward-model parameters, approximately logarithmically, which lets the authors predict the peak gold score of a run (Section 3.2).
- More reward-model data leads to better gold scores and less overoptimization; the scaling with data size is less clean than with parameter count (Section 3.3).
- Larger policies start with higher gold scores and gain less from optimization, but the amount of overoptimization, measured by the proxy-gold gap and by the KL distance at which the gold score peaks, is about the same for the two policy sizes tried (Section 3.4).
- A KL penalty in the reinforcement-learning setup raises the proxy score reachable at a given KL distance but does not move the KL-gold frontier, so its effect on the gold score is like early stopping (Section 3.6).
- The authors interpret the non-monotone curves through the Goodhart taxonomy of Manheim and Garrabrant: regressional Goodhart alone would keep the gold reward monotone in the proxy, so extremal Goodhart, the proxy failing off its training distribution, is offered as the main cause of the fall (Section 4.2).

## Limits

- The gold reward is a 6B reward model, not human labels, and the proxy labels are generated deterministically from it; the authors say the synthetic setting may not transfer to real settings, for instance because real reward models are substantially correlated (Section 2.1 and Section 4.5).
- All experiments use the InstructGPT environment, and the authors call for validation in other environments and setups; they report visually similar results on the WebGPT environment (Section 4.5).
- The authors do not expect the experiments to capture adversarial Goodhart, since the models are not powerful enough to implement adversarial strategies, and they warn that the scaling laws may break down when they are (Section 4.2.4).
- The proxy-score fits are less reliable than the gold-score fits, and the functional forms are not expected to hold near zero KL (Section 3.1 and footnote 1).
- Only two policy sizes were tried, so the policy-size conclusions rest on a narrow comparison (Section 4.5).
