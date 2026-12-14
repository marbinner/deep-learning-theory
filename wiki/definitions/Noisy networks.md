---
type: definition
kind: procedure
family: rl-algorithm
summary: "Exploration in a deep reinforcement learning agent by parametric noise on the weights of its layers, whose scale is learned by gradient descent together with the rest of the parameters."
axis: algorithm
source: "[[fortunato2018noisy]]"
locator: "Section 3, Eq. (9) and the objective stated in its opening paragraph"
approach:
on-policy:
value-function:
world-model:
trust-region:
baseline:
action-space: discrete
review: draft
---

A **noisy network** is a network whose weights and biases are replaced by a learnable mean plus a learnable scale times a zero-mean noise vector of fixed statistics, so that the parameters it is run with are random, and whose loss is the expectation of the loss of the network over that noise: with the parameters $\theta = \mu + s \odot \varepsilon$, where $\mu$ and $s$ are learned and $\varepsilon$ carries no learnable parameter, the objective is $\bar{\mathcal{L}}(\mu, s) = \mathbb{E}\,[\mathcal{L}(\mu + s \odot \varepsilon)]$; the scale of the noise is learned with gradient descent along with the rest of the network, and the paper proposes that this training drives the level of noise injected into the parameters down or up as needed (Section 3.1), while its own analysis reports that it does not necessarily drive it down (Section 4.2). A layer with $m_{l-1}$ inputs and $m_l$ outputs takes its input $x$ to

$$W^{(l)}x + b^{(l)} \;\longrightarrow\; \bigl(\mu^{(l)} + s^{(l)} \odot \varepsilon^{(l)}\bigr)x + \beta^{(l)} + v^{(l)} \odot \zeta^{(l)},$$

the four learnable objects $\mu^{(l)}, s^{(l)}, \beta^{(l)}, v^{(l)}$ standing in place of the weight matrix $W^{(l)}$ and the bias $b^{(l)}$ of [[Notation for data and models|the wiki's notation]], $\odot$ the entrywise product, and $\varepsilon^{(l)}, \zeta^{(l)}$ the noise of the weights and of the bias. [[fortunato2018noisy]] draws the noise independently for every entry of a weight matrix, or factorised over the inputs and the outputs of the layer, and the paper says its noise is the only exploration mechanism of the method (Section 5): its noisy [[Deep Q-network]] and its noisy [[Dueling network]] act greedily with respect to the randomised action-value function in place of an $\varepsilon$-greedy policy, and its noisy [[Asynchronous advantage actor-critic]] drops the entropy bonus of the policy loss: with noisy weights, the paper says, sampling the parameters corresponds to choosing a different current policy, which naturally favours exploration, so the artificial entropy loss can be omitted (Section 3.1).

> [!notation]
> - $\mu^{(l)}$ — the learnable mean of the weight matrix of layer $l$, in place of $W^{(l)}$.
> - $s^{(l)}$ — the learnable scale of the noise on the weight matrix of layer $l$, and $s$ the scales of every layer together: the entries of $W^{(l)}$ are $\mu^{(l)} + s^{(l)} \odot \varepsilon^{(l)}$. The source gathers the scales of every layer into one vector it writes $\Sigma$; the wiki's registry reserves that symbol for the covariance of the inputs, so this note writes the scales $s$ and does not adopt $\Sigma$.
> - $\varepsilon^{(l)}$ — the noise of the weight matrix of layer $l$: a random matrix of zero mean and no learnable parameter.
> - $\beta^{(l)}$ — the learnable mean of the bias vector of layer $l$, in place of $b^{(l)}$.
> - $v^{(l)}$ — the learnable scale of the noise on the bias vector of layer $l$.
> - $\zeta^{(l)}$ — the noise of the bias vector of layer $l$: a random vector of zero mean and no learnable parameter.
> - $\bar{\mathcal{L}}$ — the training objective of a noisy network: the expectation over the noise of the loss $\mathcal{L}$ of the network it perturbed. The source writes it `L` with a bar over it, as $\bar L$.

```quote
NoisyNets are neural networks whose weights and biases are perturbed by a parametric function of the noise. These parameters are adapted with gradient descent. More precisely, let $y=f_{\theta}(x)$ be a neural network parameterised by the vector of noisy parameters $\theta$ which takes the input $x$ and outputs $y$. We represent the noisy parameters $\theta$ as $\theta\stackrel{{\scriptstyle\rm def}}{{=}}\mu+\Sigma\odot\varepsilon$, where $\zeta\stackrel{{\scriptstyle\rm def}}{{=}}(\mu,\Sigma)$ is a set of vectors of learnable parameters, $\varepsilon$ is a vector of zero-mean noise with fixed statistics and $\odot$ represents element-wise multiplication. The usual loss of the neural network is wrapped by expectation over the noise $\varepsilon$: $\bar{L}(\zeta)\stackrel{{\scriptstyle\rm def}}{{=}}\mathbb{E}\left[L(\theta)\right]$. Optimisation now occurs with respect to the set of parameters $\zeta$. [...] where $\mu^{w}+\sigma^{w}\odot\varepsilon^{w}$ and $\mu^{b}+\sigma^{b}\odot\varepsilon^{b}$ replace $w$ and $b$ in Eq. (8), respectively.
```

## Remarks

- The source writes the parameters of one linear layer `w` and `b`, and their noisy counterparts as $\mu^{w}+\sigma^{w}\odot\varepsilon^{w}$ and $\mu^{b}+\sigma^{b}\odot\varepsilon^{b}$; this note writes the layer as layer $l$ of the wiki's notation, with $\mu^{(l)}$ and $s^{(l)}$ for the mean and the scale of its weights and $\beta^{(l)}$ and $v^{(l)}$ for those of its bias, and keeps the source's symbols as formulas inside the quote block, where they are the paper's. The source uses `p` and `q` for the number of inputs and of outputs of a layer and $x$ for the input of that layer; here $x$ is the wiki's input of the network and the sizes of the layer are its widths.
- The quote is the opening of Section 3 of [[fortunato2018noisy]], which gives the definition of a noisy network and its objective, and the sentence after Eq. (9), which says what replaces the weight matrix and the bias of a linear layer.
- What the noise is drawn from is a choice the paper leaves open inside the definition: it explores independent Gaussian noise, one draw per weight entry, and factorised Gaussian noise, one draw per input and one per output combined by a fixed function of the two, and it says that its method "is not restricted to Gaussian noise distributions" (Sections 1 and 3). The scale is likewise not part of the definition: the paper's agents initialise it to a constant and let gradient descent move it (Section 3.2).
- Where the noise is applied is also the paper's choice and not part of the definition: its DQN and Dueling agents make the fully connected layers of the value network noisy and its A3C agent those of the policy network, leaving the convolutional layers alone (Section 3.1), and the paper says the technique can be applied to any deep reinforcement learning algorithm that is trained by gradient descent (Section 5).
- The properties of the family are left empty where the source states nothing about the algorithm as a whole: it presents a noisy network as a change to an existing agent and measures it in three, the DQN and Dueling agents and A3C, which the paper calls "a policy gradient algorithm" (Section 2.2) and, in the part on noisy agents, "an on-policy algorithm" (Section 3.1), so `approach`, `on-policy`, `value-function`, `world-model`, `trust-region` and `baseline` take no single value here. The note leaves `built-from` empty as a cataloguing choice, not a claim of the paper: the paper presents NoisyNet as a change applied to an existing agent — it says the idea "can be applied to any deep RL algorithms that can be trained with gradient descent" (Section 5) — rather than as an algorithm built from another entry of the catalogue.
- The agent that acts on it is what the paper calls a randomised value function, whose functional form is a neural network, and it says that randomised value functions provide a provably efficient means of exploration, citing earlier work; it contrasts its own method with variational inference, flat-minima search and [[Thompson sampling]] by what it maintains during training, and does not claim a posterior over the weights (Section 1). The paper states no theory of its own.
