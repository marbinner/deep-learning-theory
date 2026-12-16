---
type: result
summary: On simulated control tasks and on constructed language-model preference datasets, a latent-conditional Bradley-Terry reward model recovers the multi-modal distribution of users' rewards that a unimodal Bradley-Terry model averages away.
rigor: empirical
provenance: published
source: "[[poddar2024personalizing]]"
locator: "Sections 6 and 7, Table 1"
assumes: ["[[Rater-specific utilities with Bradley-Terry judgments]]"]
unreported: [initialization, algorithm, regime]
about: ["[[Learning from inconsistent preferences]]"]
review: draft
---

Under [[Rater-specific utilities with Bradley-Terry judgments]], on the simulated control tasks of [[poddar2024personalizing]] (Maze-Navigation, Ravens-Manipulation, Habitat-Rearrange, Habitat-Tidy) and on constructed language-model preference datasets (Pets, and UltraFeedback-P with two and four user types built from UltraFeedback's fine-grained attribute scores), a latent-conditional Bradley-Terry reward model infers each annotator's latent context from a batch of that annotator's comparisons — the source's one additional requirement over standard RLHF — and reconstructs the multi-modal distribution of users' rewards, while a unimodal Bradley-Terry reward model averages over the modes: its policy converges to the wrong goal on Maze-Navigation, and on the other three tasks it fails in the way each description gives, randomly choosing a goal location (Ravens-Manipulation), not placing the bowl at the preferred location (Habitat-Rearrange) and ignoring the users' preferences over sorting the objects (Habitat-Tidy). The latent-conditional model reaches 100% reward accuracy on both Pets splits and 74.75% and 61.49% on UF-P-2 and UF-P-4; the Bradley-Terry and distributional-preference-learning baselines stay near chance on UF-P-2 and UF-P-4, but on Pets (Full) they reach 94.92% and 95%, which the source attributes to the datasets being imbalanced so that the baselines fit only the preferences of the majority group rather than adapt to the divergent preferences.

> [!notation]
> - $z$ — the latent variable that stands for the hidden context of an annotator: the user characteristics that determine their reward, inferred from that annotator's comparisons.
> - $s$ — a state: the object whose preference is judged; the source writes a pair of states $s_{\mathrm{A}}$ and $s_{\mathrm{B}}$.
> - $q_\psi$ — the variational posterior: the encoder that infers the latent $z$ from a set of comparisons of one annotator.
> - $\psi$ — the parameters of the variational posterior $q_\psi$.
> - $\omega$ — the parameters of the latent-conditional reward model; the source writes them `\phi`.

```quote
The standard BTL formulation described in Section 3 is based on the assumption that all annotators $h\in\mathrm{H}$ share a single underlying reward function $r_{\phi}(s)$. This does not hold in practice with a diverse range of annotators. [...] the latent-conditional reward $r_{\phi}(s,z)$ is a function of latent $z$ along with state $s$, and preference likelihoods can be expressed with a latent-conditional BTL model. [...] We see that the BTL baseline with an MLP model averages the different underlying rewards and learns an inaccurate reward model [...] In contrast, VPL infers the hidden user context using the latent variable formulation and accurately recovers the multi-modal reward distribution. [...] In Table 1, we see that VPL is able to learn a more accurate reward model across all the datasets, capturing the multi-modality in the language preference data.
```

## Method

The source reports this as an experiment, not a theorem, and gives no proof. The reward is a latent-conditional Bradley-Terry model $r_\omega(s, z)$; the latent $z$ standing for the annotator's hidden context is inferred by a variational posterior $q_\psi$ from a set of comparisons of the same annotator, trained through an ELBO. The control tasks use simulated humans with multi-modal reward functions; the language experiments use GPT2 or Llama2-7B on synthetic or constructed users. Reward accuracy is measured against the users' own labels.

## Remarks

- The users in the language experiments are synthetic, built from UltraFeedback's attribute scores or from pet rankings; the paper says so as a limitation. The realistic preference datasets do not exist at scale.
- The reward accuracies are measured against the synthetic users' own labels, and the paper reports no downstream policy or human-evaluation result on the language tasks.
- The method recovers a distribution over rewards indexed by a latent, but it does not identify which real user produced which judgment when the judge's identity is hidden; it assumes a batch of comparisons from the same annotator is available to infer the latent.