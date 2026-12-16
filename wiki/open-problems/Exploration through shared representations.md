---
type: open-problem
summary: "Which similarities between states let a reward observed in one part of an environment guide exploration in another without introducing persistent bias?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When an agent's exploration is guided by how similar its current state is to states it has already explored, which properties must that similarity have for a reward observed in one part of the environment to direct exploration in another, and under what conditions does the guidance stop biasing exploration — for instance by luring the agent to a state that is novel in the wrong way, such as a source of noise?

## The question

The exploration bonuses of deep reinforcement learning replace a sparse extrinsic reward with a sum that includes an intrinsic reward computed from the agent's own state representation: the error of a forward model in a learned feature space ([[pathak2017curiosity]], Section 2.2), the error of a predictor matching a fixed random network ([[burda2019exploration]], Section 2.2), a pseudo-count from a density model over states ([[bellemare2016unifying]], Section 3.1), or the agreement between a latent displacement and a goal set in that latent space ([[vezhnevets2017feudal]], Section 3.2). Every one of these defines "new" or "interesting" through similarities between states — distances in a learned embedding, density-model probabilities, prediction errors — so a reward observed in one part of the environment guides exploration in another exactly when the representation treats the two parts as similar. The question this page asks is which similarities are the right ones: what property of the state similarity must hold for the intrinsic reward to lead the agent to states that carry extrinsic reward, and when does the same mechanism introduce a persistent bias — an attractor such as the noisy TV of [[Adding a noisy TV to a Unity maze slows curiosity-driven learning]], or a feature space that discards the variation that matters.

No paper this page cites states this question as a formal conjecture. The closest published statements are design arguments: [[burda2019exploration]] argues that making the prediction target deterministic removes the stochasticity source of prediction error (Section 2.2.1), and [[pathak2017curiosity]] argues that an inverse-dynamics feature space has "no incentive" to encode environmental features that are not influenced by the agent's actions (Section 2.2). Neither defines the similarity class, the bias, or the guidance precisely enough to check. A precise statement would have to fix:

1. **The similarity.** A metric or density over states — the embedding of a learned encoder, a density model, a random-feature map — and what it is allowed to depend on: the observations alone, the agent's actions, or both.
2. **The guidance.** A quantity that measures how much the intrinsic reward, observed in the part of the environment already explored, directs the agent to the part it has not explored: a coverage rate, a hitting time to the rewarding states, or the fraction of runs that reach the reward.
3. **The bias.** A persistent deviation of the induced visitation from what the extrinsic reward alone would produce — an attractor that keeps drawing the agent after the extrinsic reward is found, or a representation that makes two states with different extrinsic value indistinguishable. "Persistent" is what separates it from a transient slowdown of the kind [[burda2018large]] measures with the noisy TV, where long runs do sometimes converge to the reward.
4. **The setting.** The environment class the claim ranges over: finite Markov decision processes with deterministic or stochastic transitions, partially observable or not, with reward sparse in states or in observations.

## What is known

Four groups of results speak to the question, all empirical: which feature space the similarity is computed in, what happens when the similarity ignores uncontrollable variation, what happens when the prediction target is stochastic, and what a hierarchical agent does when the similarity is a learned latent space of its own.

**On hard VizDoom navigation, the space the prediction error is measured in changes the result.** The same agent and the same exploration algorithm perform differently when the prediction error is measured in a learned feature space rather than in the raw observation space ([[pathak2017curiosity]], Section 4.1): the feature-space curiosity reaches the goal in 66% of runs in the hardest setting, where pixel-space curiosity never does:

![[Curiosity in an inverse-dynamics feature space beats curiosity in pixel space on hard VizDoom navigation]]

The feature space is learned by an inverse-dynamics task, so the similarity it defines keeps the variation the agent's actions can cause and discards the rest; the source reads the pixel-space failure as the difficulty of predicting textures that vary across rooms ([[pathak2017curiosity]], Section 4.1). The same choice appears in the large-scale study, where inverse-dynamics features appear to generalize better to novel levels of Super Mario Bros. than random frozen features — a result the source says needs more analysis across a large variety of environments — although random features are the more stable of the two across environments ([[burda2018large]], Sections 3.1 and 3.2).

**A similarity that ignores uncontrollable variation is robust to it.** With 40% of the observation replaced by white noise that affects neither the agent nor its reward, the feature-space agent still achieves a perfect score while the pixel-space agent, which had succeeded without the noise, suffers significantly ([[pathak2017curiosity]], Section 4.1, Figure 6). The paper argues in Section 2.2 that the feature space has no incentive to encode environmental features that are not influenced by the agent's actions; in Section 4.1 it reports that, in contrast to the pixel-space agent, the feature-space agent is insensitive to the added noise.

**A stochastic similarity target biases exploration toward the noise.** When the transitions are random the expected reward of a forward-dynamics bonus is the entropy of the transition even for a perfect model, so the agent seeks the highest-entropy transitions ([[burda2018large]], Section 5). The noisy-TV experiment makes this concrete: adding a TV that randomly changes channels to the Unity maze drastically slows curiosity-driven learning for both feature spaces studied, though long runs do sometimes reach the reward:

![[Adding a noisy TV to a Unity maze slows curiosity-driven learning]]

The design answer is to make the prediction target deterministic and inside the predictor's model class: the source states that RND obviates the stochasticity and model-misspecification sources of prediction error, since the target network can be chosen to be deterministic and inside the model class of the predictor (Section 2.2.1); its ablation of the prediction problem, holding the rest of the method fixed, finds the forward-dynamics variant performing significantly worse than RND on three of the six hard exploration Atari games and similarly on the other three (Section 3.6):

![[Random network distillation avoids the noisy-TV problem by construction]]

**A learned latent space can carry the reward that trains the Worker.** When the similarity is a latent space the agent learns itself, the intrinsic reward can be defined through it: in FeUdal Networks the Worker is rewarded for moving its latent state in the direction the Manager set, and on Montezuma's Revenge this solves the first room in under 200 epochs, while the flat recurrent baseline takes more than 300 epochs to reach the score that corresponds to solving it, with the learned sub-goals turning out to be meaningful milestones:

![[Directional latent goals let a feudal agent solve Montezuma's Revenge's first room faster than an LSTM baseline]]

This page asks what none of these results measure: the bias the hub's question names — whether the similarity that makes exploration work also makes it fail in a way that persists, and under what conditions on the similarity it does not.

## What a solution would have to show

1. **A definition of the bias that separates it from a slowdown.** The noisy-TV experiment shows a drastic slowdown that long runs sometimes overcome ([[burda2018large]], Section 5); a persistent bias would be an attractor the agent does not leave even after the extrinsic reward is found, or a representation error that survives more training. No source this page cites measures either, and the sources that design against the noisy TV ([[burda2019exploration]], Section 2.2.1) do so by argument, not by measuring what remains.

2. **A condition on the similarity, stated in one setting.** The evidence points at three properties — the similarity should keep the variation the actions can cause (inverse-dynamics features), discard the variation no action affects (the white-noise robustness), and be computed against a deterministic target (RND) — but no source states a condition that covers all three and predicts when each is needed. A solution would state such a condition on a named environment class, for instance finite Markov decision processes with stochastic transitions, and show which of the three properties the class needs.

3. **A guidance statement with a quantity.** The results above measure reaching a goal or a score, not how the similarity directs exploration between parts of the environment. A solution would quantify the guidance — the fraction of extrinsic-reward-bearing states visited per unit of exploration, or a hitting time — and relate it to a parameter of the similarity, such as how much the embedding separates states with different extrinsic value.

4. **A separation between the representation's errors and the environment's noise.** The RND argument removes the environment's stochasticity from the target but not the predictor's own error, and the source does not measure the residual error of a perfectly distilled target ([[burda2019exploration]], Section 2.2.1). A solution would say what bias remains when the predictor is imperfect, and whether that bias is persistent.

5. **A result that is not one environment.** Each of the statements above is measured in one environment — VizDoom, the Unity maze of [[burda2018large]], Montezuma's Revenge — with one policy-optimization algorithm each, and no paper's other environments test it. A solution would hold across environment classes, or state the class it holds in.

## Approaches tried

**Feature spaces learned from the agent's own actions.** [[pathak2017curiosity]] learns the similarity by an inverse-dynamics task: the encoder keeps only what predicts the action taken between two states, and the forward model's error in that space is the intrinsic reward. The paper reports two simulated environments (VizDoom and Super Mario Bros.) with an A3C policy and no theory; on VizDoom it shows robustness to added noise and better goal-reaching than pixel-space curiosity. [[burda2018large]] scaled the same idea to 54 environments and compared four feature spaces, finding inverse-dynamics features appear to generalize better to novel Mario levels while random frozen features are the more stable of the two; it left the choice of feature space open and measured the noisy-TV slowdown without quantifying it.

**Deterministic prediction targets.** [[burda2019exploration]] removes the stochasticity and misspecification sources of prediction error by predicting a fixed random network's output, a deterministic function of the observation inside the predictor's model class. The paper reports state-of-the-art results on several hard exploration Atari games and a controlled comparison against a forward-dynamics target; it states that global exploration over long horizons is beyond the method (Section 5), and it does not measure the residual error of an imperfect predictor.

**Hierarchical agents with a learned latent state.** [[vezhnevets2017feudal]] defines the reward that trains its Worker through a latent space the agent learns: a Manager sets directional goals at a lower temporal resolution and a Worker is intrinsically rewarded for following them. The paper reports faster credit assignment on Montezuma's Revenge and on memory tasks, and transfer of the transition policy across action repeats, and it does not measure what the latent-space reward biases; it states that its update rule is the proper transition policy gradient if the assumed von Mises-Fisher form of the transition model is correct (Section 3.3).

**Counting through a density model.** [[bellemare2016unifying]] defines the similarity through a density model over states and turns its change into a pseudo-count bonus, with a theorem relating information gain to the inverse square root of the pseudo-count (Theorem 1). The paper reports state-of-the-art results on Montezuma's Revenge at the time of writing, derived by generalizing count-based exploration from the tabular setting to a density model over states.