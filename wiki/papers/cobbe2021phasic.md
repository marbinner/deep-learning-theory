---
type: paper
title: "Phasic Policy Gradient (ICML 2021)"
authors: ["Karl Cobbe", "Jacob Hilton", "Oleg Klimov", "John Schulman"]
year: 2021
venue: "Proceedings of the 38th International Conference on Machine Learning (ICML 2021), PMLR 139:2020-2027"
arxiv: "2009.04416"
summary: "Introduces Phasic Policy Gradient (PPG), an on-policy actor-critic method that alternates PPO updates with an auxiliary phase that distils value-function features into the policy."
review: draft
---

The paper introduces the catalogue entry [[Phasic policy gradient]], whose name is the paper's title. A note's name and title are unique in the wiki, so this note's title carries the venue; the record of its arXiv identifier keeps the paper's own title, "Phasic Policy Gradient".

## What it shows

- **The two phases.** PPG alternates a policy phase, in which the agent is trained with Proximal Policy Optimization, and an auxiliary phase, in which features from the value function are distilled into the policy network through a joint objective of an auxiliary loss and a behavioural-cloning loss; the novel contribution over PPO is the periodic auxiliary phase (Section 2, Abstract).
- **Disjoint networks.** During the policy phase the policy and the value function are trained with disjoint networks, and the policy network carries an auxiliary value head that shares all parameters with the policy except the final linear layers; the auxiliary head exists only to train representations for the policy (Section 2, Figure 1).
- **The objectives.** The policy phase optimizes the clipped surrogate objective of PPO plus an entropy bonus, and the value network is fitted to value targets computed with generalized advantage estimation; the auxiliary phase optimizes a joint objective of the auxiliary loss and a behavioural-cloning term, weighted by a coefficient the paper writes `β_clone`, on the data collected in the policy phase, and also performs additional value-function training (Section 2, and the equations for `L^clip`, `L^value`, `L^joint` and `L^aux`).
- **The two observations.** The paper states that interference between policy and value-function optimization can hurt performance when parameters are shared, and that value function optimization often tolerates a significantly higher level of sample reuse than policy optimization (Section 1, Section 3).
- **Sample efficiency.** On the 16 Procgen Benchmark environments, PPG achieves significantly better sample efficiency than a highly tuned PPO baseline in nearly every environment, with the standard deviation computed across 3 runs where feasible (Section 3, Section 3.1, Figure 2).
- **Hyperparameters.** A single policy epoch is almost always optimal or near-optimal, additional auxiliary epochs are generally beneficial with performance tapering off around 6, and relatively infrequent auxiliary phases are critical: the defaults are `N_π` 32, `E_π` 1, `E_V` 1, `E_aux` 6 and `β_clone` 1 (Sections 3.2 to 3.4, Appendix A.1).
- **Variants.** A fixed KL penalty with weight 1 performs remarkably similarly to clipping; a single-network variant that detaches the value-function gradient at the last shared layer during the policy phase performs almost as well as the default two-network PPG (Sections 3.5 and 3.6, Figures 6 and 7).

## Limits

- The findings are experiments on Procgen Benchmark only; the paper says that the importance of representation sharing varies between environments, that sharing is critical in Procgen environments, and that PPG is therefore most likely to outperform PPO in environments with high-dimensional, particularly vision-based, observations (Section 3.1).
- The paper reports no theorem. Its statements about the optimal level of sample reuse are empirical conclusions from its sweeps, and it says that various hyperparameters will influence the result, for instance that an artificially low learning rate would make more policy sample reuse advantageous (Section 3.2).
- The ablation in Appendix C finds that optimizing the value loss during the auxiliary phase is not an essential element of PPG, only a slight advantage over moving that training into the policy phase (Appendix C, Figure 9).
