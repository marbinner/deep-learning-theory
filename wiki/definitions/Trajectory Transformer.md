---
type: definition
kind: procedure
family: rl-algorithm
aliases: [TT]
summary: "A reinforcement learning algorithm that models the joint distribution of trajectories as a Transformer sequence model over discretized tokens of states, actions and rewards, and plans by beam search biased towards high cumulative reward."
axis: algorithm
source: "[[janner2021offline]]"
locator: "Sections 3, 3.1 and 3.2"
approach: model-based
on-policy: false
value-function: true
world-model: true
trust-region: none
baseline:
action-space: [discrete, continuous]
review: draft
---

The **Trajectory Transformer** is a reinforcement learning algorithm that treats a trajectory as an unstructured token sequence and models its distribution with a [[Transformers|Transformer]] decoder, planning by beam search over the tokens it generates. A trajectory of $T$ steps with $N$-dimensional states $s_t$, $M$-dimensional actions $a_t$ and scalar rewards $r_t$ is written as the interleaved sequence

$$\tau = (s_1, a_1, r_1, s_2, a_2, r_2, \dots, s_T, a_T, r_T),$$

and for continuous states and actions each dimension is discretized independently, so that a step becomes $N+M+1$ tokens, one per state dimension, one per action dimension and the reward. Two discretizations of the continuous range of each dimension are studied: uniform, with tokens covering uniformly spaced intervals, and quantile, with each token carrying an equal share of the probability mass of the empirical data distribution. The model is a Transformer decoder mirroring the GPT architecture, trained by teacher forcing to maximize the log-likelihood of the trajectory tokens,

$$\mathcal{L}(\theta) = \sum_{t \in [T]} \Big( \sum_{i=1}^{N} \log P_\theta\big(s_t^i \mid s_t^{<i}, \tau_{<t}\big) + \sum_{j=1}^{M} \log P_\theta\big(a_t^j \mid a_t^{<j}, s_t, \tau_{<t}\big) + \log P_\theta\big(r_t \mid a_t, s_t, \tau_{<t}\big) \Big),$$

the sum of the log-probabilities the model gives to each token after the tokens before it, where $\tau_{<t}$ is the part of the trajectory of the first $t-1$ steps and $s_t^{<i}$, $a_t^{<j}$ the first $i-1$ state dimensions and $j-1$ action dimensions of step $t$. For offline reinforcement learning the search is turned from likelihood-maximizing to reward-maximizing: each transition is augmented with the reward-to-go $G_t = \sum_{t' \in [t, T]} \gamma^{t'-t} r_{t'}$, discretized and predicted like the other tokens, and during planning full transitions are sampled by likelihood-maximizing beam search and sequences of transitions are filtered by their cumulative reward plus the reward-to-go estimate. The same decoding procedure, with likelihood-maximizing beam search instead, gives a receding-horizon imitation controller, and by conditioning on a desired final state prepended to the sequence it gives a goal-reaching method.

> [!notation]
> - $T$ — the number of steps of a trajectory.
> - $s_t$ — the state of the environment at step $t$; $s_t^i$ its $i$-th dimension, and $s_t^{<i}$ its first $i-1$ dimensions.
> - $a_t$ — the action taken at step $t$; $a_t^j$ its $j$-th dimension, and $a_t^{<j}$ its first $j-1$ dimensions.
> - $r_t$ — the scalar reward received at step $t$.
> - $G_t$ — the reward-to-go from step $t$: the discounted sum of the rewards from step $t$ to the end of the episode.
> - $\tau$ — a trajectory: the interleaved sequence of states, actions and rewards of its steps; $\tau_{<t}$ its part from the first step to step $t-1$.
> - $N$, $M$ — the dimensions of the state and of the action.
> - $\gamma$ — the discount factor of the reward-to-go.
> - $P_\theta$ — the conditional probabilities of the token sequence induced by the model with parameters $\theta$.
> - $Q$ — the action value of the $Q$-function that replaces the reward-to-go estimate in the $Q$-guided planning variant.

```quote
[...] using a Transformer architecture to model distributions over trajectories and repurposing beam search as a planning algorithm. [...] By replacing the log-probabilities of transitions with the predicted reward signal, we can use the same Trajectory Transformer and search strategy for reward-maximizing behavior. [...] To address this issue, we augment each transition in the training trajectories with reward-to-go: $R_{t}=\sum_{t^{\prime}=t}^{T}\gamma^{t^{\prime}-t}r_{t^{\prime}}$ and include it as an additional quantity, discretized identically to the others, to be predicted after immediate rewards $r_{t}$. [...] More specifically, we sample full transitions $(\mathbf{s}_{t},\mathbf{a}_{t},r_{t},R_{t})$ using likelihood-maximizing beam search, treat these transitions as our vocabulary, and filter sequences of transitions by those with the highest cumulative reward plus reward-to-go estimate. [...] We can use this directly as a goal-reaching method by conditioning on a desired final state $\mathbf{s}_{T}$.
```

## Remarks

- The source writes the trajectory, the states and the actions in bold, with the dimension as a superscript; this note writes them in lower case, as the wiki writes vectors, and keeps the superscript and the subscripts. The source's `L` for the training objective is the wiki's $\mathcal{L}$, written here as a function of the parameters, following [[Decision Transformer]]; the source's `V` for the per-dimension vocabulary size this note leaves unnamed, since it is a number of the experiments (100 bins, Appendix E) and not of the definition.
- `value-function: true` records that the model learns reward and reward-to-go tokens, which the source uses as value estimates to add to the cumulative rewards during planning (Section 3.2), and that on the sparse-reward AntMaze tasks its reward-to-go estimate is replaced by a $Q$-function of [[Implicit Q-learning]] trained by dynamic programming as the search heuristic (Section 4.2). The reward-to-go of the behavior policy is a Monte Carlo estimate, not a Bellman backup, and the source says it serves only as a heuristic to guide the search.
- `world-model: true` records that the source presents the algorithm as model-based: it samples candidate action sequences, evaluates their effects with a predictive model and selects the reward-maximizing trajectory, which it describes as a model-based planning algorithm reached by a sequence-modeling route, conceptually an instance of model-predictive control (Sections 3.2 and 5).
- `approach: model-based` and `trust-region: none` record what the source says of the algorithm itself: the source states no trust region for the planner, and reads the replacement of a transition's log-probability by its reward as replacing it by its log-probability of optimality, in the control-as-inference view (Section 3.2). `baseline` is left empty: the source subtracts nothing from a return to reduce the variance, but states no baseline for that step and neither its absence.
- `on-policy: false` records the offline setting the source evaluates: the model is trained on a fixed dataset of trajectories collected before training and the planner takes no further action in the environment during training (Sections 1 and 4.2); the source also reports goal-reaching and imitation experiments on datasets collected by pretrained agents (Section 4.2).
- `action-space: [discrete, continuous]` records both spaces the source's algorithm handles: continuous states and actions are discretized into tokens (Section 3.1), and the action space of the procedurally-generated maps of Appendix F is discrete, with seven actions.
- The discretization schemes and the hyperparameters of the search are numbers of the experiments, not of the definition: the source uses a per-dimension vocabulary of 100 bins, a beam width of 256, a planning horizon of 15 transitions, a context of 5 transitions, actions sampled from the most likely 20 per cent of action tokens and next observations decoded greedily (Appendix E). The model is a Transformer decoder of four layers and four self-attention heads with token embeddings of dimension 128 and dropout 0.1 at the end of each block, trained with Adam at a learning rate of $2.5\cdot 10^{-4}$, a batch size of 256 and 80 epochs (Sections 3.1 and A); the source compares the two discretizations empirically on the D4RL locomotion tasks and finds them similar except on HalfCheetah-Medium-Expert, where the quantile discretization scores more than twice the uniform one (Section 4.2, Table 1).
- The source's [[Decision Transformer]] is a concurrently developed sequence-modeling approach that conditions on a desired return instead of planning with beam search (Sections 2 and 4.2).
- The source reports that the model is a more reliable long-horizon predictor than a feedforward Gaussian dynamics model ensemble, even a Markovian variant of the same architecture performs similarly on fully-observed environments, and that with a $Q$-function as the search heuristic it outperforms all prior methods on the AntMaze navigation tasks (Sections 4.1 and 4.2, Figures 2 and 3, Table 2). The authors note that prediction with the Transformer is slower and more resource-intensive than with single-step models, precluding real-time control, and that discretizing continuous data in principle bounds the prediction precision (Section 5).
