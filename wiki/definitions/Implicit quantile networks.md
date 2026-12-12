---
type: definition
kind: procedure
family: rl-algorithm
summary: "A distributional variant of DQN that learns the full quantile function of the return by sampling quantile levels and feeding each level's embedding, multiplied element-wise with the state features, to the network."
axis: algorithm
source: "[[dabney2018implicit]]"
locator: "Sections 3 and 3.1"
variant-of: "[[Quantile regression DQN]]"
built-from: "[[Deep Q-network]]"
approach: value-based
on-policy: false
value-function: true
world-model: false
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**Implicit quantile networks** (IQN) is a distributional variant of the [[Deep Q-network]] that learns the full quantile function of the state-action return, rather than a fixed grid of quantiles as [[Quantile regression DQN|QR-DQN]] does. For a state $s$ and an action $a$, the network outputs the quantile value $Z_\tau(s,a)$ of the random return $Z(s,a)$ at any level $\tau \in [0,1]$, so that a level $\tau \sim \operatorname{Unif}([0,1])$ drawn from a base distribution yields a sample from the return distribution that the network implicitly defines. The network combines the convolutional features $\psi(s)$ of DQN with an embedding $\xi(\tau)$ of the level, entry by entry,

$$Z_\tau(s,a) \approx q\bigl(\psi(s) \odot \xi(\tau)\bigr)_a, \qquad \xi_j(\tau) = \operatorname{ReLU}\Bigl(\sum_{i=0}^{m-1} \cos(\pi i \tau)\, w_{ij} + b_j\Bigr),$$

where $q$ is the fully connected output of the network, $\odot$ the element-wise (Hadamard) product, $m$ the dimension of the embedding, and $w_{ij}$ and $b_j$ its learned weights and biases. For two levels $\tau, \tau' \sim \operatorname{Unif}([0,1])$ drawn independently, the sampled temporal difference at step $t$ is

$$\delta^{\tau,\tau'}_t = r_t + \gamma Z_{\tau'}(s_{t+1}, a') - Z_\tau(s_t, a_t),$$

with $r_t$ the reward received, $\gamma$ the discount factor and $a'$ the greedy action at the next state, and the loss is the Huber quantile regression loss $\rho^\kappa_\tau$ with threshold $\kappa$, summed over the $N$ sampled levels and averaged over the $N'$ sampled target levels:

$$\mathcal{L} = \frac{1}{N'}\sum_{i=1}^{N}\sum_{j=1}^{N'} \rho^\kappa_{\tau_i}\bigl(\delta^{\tau_i,\tau'_j}_t\bigr).$$

A distortion risk measure $\beta \colon [0,1] \to [0,1]$ reweights the levels, the identity giving the risk-neutral case: the policy then acts greedily on the distorted expectation $\mathbb{E}_{\tau \sim \operatorname{Unif}([0,1])}\bigl[Z_{\beta(\tau)}(s,a)\bigr]$, so that a non-uniform sampling distribution of $\tau$ yields a risk-sensitive policy. On the 57 Atari 2600 games of the [[Arcade Learning Environment]], the risk-neutral agent improves over [[Quantile regression DQN|QR-DQN]] and nearly matches [[Rainbow]], and the paper uses the learned distributions to study risk-sensitive policies.

> [!notation]
> - $s$ — a state of the environment; $s_t$ the state at step $t$ and $s_{t+1}$ the state after it.
> - $a$ — an action; $a_t$ the action taken at step $t$ and $a'$ the greedy action at the next state.
> - $r_t$ — the reward received at step $t$.
> - $\gamma$ — the discount factor of the return.
> - $Z$ — the random return of a state-action pair; $Z_\tau$ is its quantile value at level $\tau$: the value that the return falls at or below with probability $\tau$.
> - $\tau$ — a quantile level in $[0,1]$; $\tau'$ is a second level drawn independently of it.
> - $\beta$ — a distortion risk measure: a monotone reweighting of the quantile levels.
> - $\psi(s)$ — the features that the convolutional layers of the network compute from the state $s$.
> - $\xi(\tau)$ — the embedding of the level $\tau$; $\xi_j(\tau)$ its $j$-th entry.
> - $q$ — the fully connected layers of the network, which map the merged features to one quantile value for each action.
> - $\kappa$ — the threshold of the Huber quantile regression loss.
> - $\rho^\kappa_\tau$ — the Huber quantile regression loss at level $\tau$ with threshold $\kappa$.
> - $\delta^{\tau,\tau'}_t$ — the sampled temporal difference at step $t$ for a level $\tau$ and a target level $\tau'$.
> - $N$ — the number of levels sampled for the loss; $N'$ the number of target levels.
> - $\operatorname{ReLU}$ — the rectifier, $\max(0, \cdot)$, applied to each entry.

```quote
We now introduce the implicit quantile network (IQN), a deterministic parametric function trained to reparameterize samples from a base distribution, e.g. $\tau\sim U([0,1])$, to the respective quantile values of a target distribution. [...] We propose to model the state-action quantile function as a mapping from state-actions and samples from some base distribution, typically $\tau\sim U([0,1])$, to $Z_{\tau}(x,a)$, viewed as samples from the implicitly defined return distribution. [...] For our network we use the same functions $\psi$ and $f$ as in DQN, but include an additional function $\phi\colon[0,1]\to\mathbb{R}^{d}$ computing an embedding for the sample point $\tau$. We combine these to form the approximation $Z_{\tau}(x,a)\approx f(\psi(x)\odot\phi(\tau))_{a}$, where $\odot$ denotes the element-wise (Hadamard) product.
```

## Remarks

- The source writes the sample embedding as `\phi`, the state as `x`, the embedding dimension as `n`, and the fully connected layers as `f`; this note writes the embedding $\xi$, the state $s$, the embedding dimension $m$, and the fully connected layers $q$. The wiki reserves $\varphi$ for the activation function, $n$ for the number of training examples and $f$ for the output of the model, and its spelling is $\operatorname{Unif}$ for the uniform distribution.
- The source's policy is written `\pi_{\beta}`; this note names it in words and writes only the greedy action $a'$ it returns, because $\pi$ is the circle constant of the wiki, which the embedding formula uses.
- The catalogue properties come from what the source states. It calls IQN "a simple distributional generalization of the DQN algorithm" (Section 1) and builds its network on "the Q-network of a regular DQN" (Appendix): the approach is value-based and learns a value function, here a distribution over returns whose mean is the value, and it learns no model of the environment. Its experiments use the discrete action set of the Atari 2600 games. The update has neither a trust region nor a baseline: the loss of Equation 3 is a quantile-regression loss with no constraint term, and no baseline is subtracted from the return. The source does not say in one sentence that the agent is off-policy; it keeps the training regime of DQN and of [[Quantile regression DQN|QR-DQN]], including "a target network" for the Bellman target and "all other hyperparameters ... the ones used by Dabney et al. (2018)" (Appendix), and it is filled as DQN is.
- IQN is a variant of [[Quantile regression DQN]]: the source extends it "from learning a discrete set of quantiles to learning the full quantile function" (Section 1), and the network reuses DQN's convolutional stack and fully connected output, which is what `built-from` names.
- The numbers of the implementation are not properties of the entry: the paper fixes the embedding dimension at $m=64$ with a ReLU after a cosine basis, the multiplicative merge, and $32$ samples for the policy, and finds that $N=N'=8$ appears to be sufficient for the majority of the long-term improvement (Sections 3.1 and Appendix). The number of levels is a choice of each run, not of the algorithm, which is defined for any $N$ and $N'$.
- The paper states no result about IQN: it says that "there are many areas in need of additional theoretical analysis" and lists as open whether sample-based convergence and the contraction results for a fixed grid of quantiles extend to the approximate quantile functions of IQN, and whether convergence holds for risk-sensitive policies (Section 6).
