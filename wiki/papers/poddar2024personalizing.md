---
type: paper
title: "Personalizing Reinforcement Learning from Human Feedback with Variational Preference Learning"
authors: ["Sriyash Poddar", "Yanming Wan", "Hamish Ivison", "Abhishek Gupta", "Natasha Jaques"]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024)"
arxiv: "2408.10075"
doi: "10.52202/079017-1664"
summary: "Models preference labels from a diverse population with a latent-conditional Bradley-Terry model, inferring each annotator's latent context from a batch of that annotator's comparisons."
review: draft
---

## What it shows

- Frames multi-modal reward learning as a latent-variable problem: a latent $z$ stands for the hidden context of an annotator, preferences follow a latent-conditional Bradley-Terry model $p(y=1\mid s_{\mathrm{A}}, s_{\mathrm{B}}, z)$, and a variational posterior $q_\psi(z\mid\cdot)$ is inferred from a set of comparisons of the same annotator, trained through an ELBO (Section 4). The only requirement over standard RLHF is a set of annotated pairs from the same annotator.

> [!notation]
> - $z$ — the latent variable that stands for the hidden context of an annotator: the user characteristics that determine their reward, inferred from that annotator's comparisons.
> - $s$ — a state: the object whose preference is judged; the source writes a pair of states $s_{\mathrm{A}}$ and $s_{\mathrm{B}}$ and generalizes to trajectories or snippets. The subscripts `\mathrm{A}` and `\mathrm{B}` name the two states of the pair and are upright labels, not symbols.
> - $q_\psi$ — the variational posterior: the encoder that infers the latent $z$ from a set of comparisons of one annotator, with parameters $\psi$.
> - $\psi$ — the parameters of the variational posterior $q_\psi$.

- Points out that the standard Bradley-Terry formulation assumes all annotators share a single reward function, which "does not hold in practice with a diverse range of annotators" (Section 4).
- Observes that pairwise preferences carry no information about the scale of rewards, so latent-conditional rewards learned for different latents come at vastly different scales; replacing raw rewards by the expected preference likelihood that a state is preferred to the states in the data puts the rewards on a common scale across latents (Section 4.1).
- Uses the variational posterior to select, by maximal information gain, the queries that carry the most information about the latent; in the control experiments this reaches the same performance with about half the queries (Sections 4.2 and 6.4).
- In simulated control tasks (Maze-Navigation, Ravens-Manipulation, Habitat-Rearrange, Habitat-Tidy) a unimodal Bradley-Terry reward model averages over the users' modes and, on Maze-Navigation, its policy converges to the wrong goal; on the other three tasks the baselines fail in the way each description gives (Section 6). VPL infers the user latent at test time and reconstructs the multi-modal reward distribution: on the navigation task it correctly infers the goal with a success rate comparable to a goal-conditioned oracle with global user information, and on the other tasks it places the box at the right location, is mostly able to identify the bowl's preferred location, and follows the preferred attributes in Habitat-Tidy.
- On synthetic and constructed language-model preference datasets (Pets, UltraFeedback-P with 2 and 4 user types built from UltraFeedback's fine-grained attribute scores), VPL with GPT2 reaches 100% reward accuracy on both Pets splits and 74.75% and 61.49% on UF-P-2 and UF-P-4, and with Llama2-7B it reaches 76.41% on UF-P-2, where the Bradley-Terry and distributional-preference-learning baselines stay near chance on the divergent sets (Section 7, Table 1).
- Robustness: with 25% of the context labels flipped at test time VPL still beats the baselines; with 50% flipped the queries carry no information about the user and VPL reduces to the Bradley-Terry baseline (Section 7.3). On a unimodal dataset VPL performs equivalently to BTL (Section 7.3, Appendix A.6).

## Limits

The realistic preference datasets do not exist at scale, so the users in the language experiments are synthetic, built from UltraFeedback's attribute scores or from pet rankings, and the paper says so as a limitation (Section 8). Adaptation to a new user assumes the user can rank a sample of fixed survey questions. The reward accuracies are measured against the synthetic users' own labels, and the paper reports no downstream policy or human-evaluation result on the language tasks.