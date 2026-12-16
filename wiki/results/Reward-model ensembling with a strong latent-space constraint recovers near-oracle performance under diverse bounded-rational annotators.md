---
type: result
summary: On six simulated tasks, a reward model held to a fixed latent reference and ensembled by confidence recovers near-oracle performance under a hundred bounded-rational annotators, where PEBBLE loses about half on Walker walk.
rigor: empirical
provenance: published
source: "[[xue2024diverse]]"
locator: "Sections 4.1–4.3"
unreported: [architecture, initialization, objective, algorithm, regime]
about: ["[[Learning from inconsistent preferences]]"]
review: draft
---

On the six simulated tasks of [[xue2024diverse]] — Walker walk, Cheetah run and Quadruped walk from DeepMind Control Suite, evaluated on the true episode return, and three Meta-world manipulation tasks (Button Press, Hammer, Sweep Into), evaluated on success rate — a preference-based reinforcement-learning algorithm (PEBBLE) fed with the pairwise judgments of a hundred scripted bounded-rational annotators, randomly sampled from a scripted team by the source, loses about half of its oracle performance on Walker walk among the three DeepMind Control Suite tasks, while the same algorithm with the reward model of [[xue2024diverse]] — its latent space held to a fixed reference distribution and its predictions ensembled by confidence — recovers nearly the oracle performance on Walker walk and learns a feasible policy on Quadruped walk, where the unmodified algorithm learns none. The gain over the unmodified algorithm grows with the number of annotators and is significant at a hundred; with a single bounded-rational annotator both stay below the oracle.

> [!notation]
> - $\kappa$ — the strength of the constraint that pulls the reward model's latent distribution towards the fixed reference distribution.
> - $N$ — the number of reward models in the confidence-based ensemble.

```quote
Unlike existing preference-based RL algorithms which interact with a single perfect scripted teacher [...], we consider the situation where there is a team of different annotators with bounded rationality to provide the preferences. [...] Compared to learning from a single perfect teacher (oracle), the performance of PEBBLE (measure on true episode return) decreases dramatically in all three tasks. For example, in Walker_walk, PEBBLE is able to achieve 1000 scores if it learns from a single expert, whereas the value is nearly half of the preferences are from different annotators. [...] After integrating our method [...], we can find significant performance increases in all three tasks: our method is able to achieve almost the same performance as the oracle in Walker_walk, while the performance gap between our method and its upper bound (oracle) is very narrow in Cheetah_run. In Quadruped_walk, PEBBLE is unable to learn a feasible policy, while our proposed method still achieves near-optimal performance. [...] the performance gain becomes quite significant when there are one hundred annotators.
```

## Method

The source reports this as an experiment, not a theorem, and gives no proof. The method: each reward model maps a state-action pair to a Gaussian latent space; a KL penalty of strength $\kappa$ pulls the latent distribution towards a fixed non-parameterized reference distribution, and the paper finds $\kappa$ must be large (it sets $\kappa = 100$) for the method to work; a confidence-based ensemble of $N$ such models aggregates their predicted rewards, up-weighting the models whose latent distributions are far from the reference. The annotators are scripted: each is a tuple of temperature, myopia, mistake probability and tie threshold drawn from the ranges the source gives, and computes its preferences from the ground-truth reward through a stochastic Bradley-Terry model, so every annotator's judgments are a noisy image of one true reward. The backbone's feedback comes from a team of randomly sampled annotators (Section 4.1); the source does not record whether each pair is judged by exactly one annotator, so this note does not assume the data-collection condition of [[Each context and response pair is shown to one randomly drawn user]], which is barreto's. Results are means and standard deviations over five runs.

## Remarks

- The setting does not include genuinely different objective functions: every scripted annotator's preferences are a noisy image of the same ground-truth reward, so what is recovered is a single shared reward that is robust to the noise, not the distinct rewards of distinct users. This is the part of [[Learning from inconsistent preferences]] that the source does not address.
- The source does not report the architecture of the reward model in a way that separates it from the backbone's, so the `architecture` part of the setup is left unreported.
- The result is on six simulated tasks with five runs each; it is not a guarantee and says nothing about the number of annotators needed beyond the ablation that the gain grows with their number.