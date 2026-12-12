---
type: definition
kind: procedure
family: rl-algorithm
summary: "An exploration bonus for reinforcement learning: the squared prediction error of a forward-dynamics model in the feature space of an inverse-dynamics network trained on the transitions the agent collects."
axis: algorithm
source: "[[pathak2017curiosity]]"
locator: "Section 2.2, Eqs. (2)-(7)"
approach: actor-critic
on-policy: true
world-model: true
action-space: [discrete]
review: draft
---

**Intrinsic curiosity module** (ICM) is an exploration bonus for reinforcement learning: an intrinsic reward equal to the error of a forward-dynamics model that predicts the representation of the next observation from the current one and the action taken, the representation being learned by an inverse-dynamics network that predicts, from two consecutive observations, the action taken between them. With $s_t$ the observation at step $t$, $a_t$ the action taken, $\chi$ the encoder shared by the two networks, $h$ the forward model and $g$ the inverse model, the inverse model is trained to predict the action,

$$\hat a_t = g\bigl(s_t, s_{t+1}; \psi_{\mathrm{I}}\bigr),$$

and the forward model to predict the next representation,

$$\hat\chi(s_{t+1}) = h\bigl(\chi(s_t), a_t; \psi_{\mathrm{F}}\bigr),$$

and the intrinsic reward of the transition is the scaled squared error of that prediction,

$$r^{\text{i}}_t = \frac{\sigma_{\mathrm{I}}}{2}\bigl\lVert \hat\chi(s_{t+1}) - \chi(s_{t+1}) \bigr\rVert^2,$$

with $\sigma_{\mathrm{I}} > 0$ a scaling factor. The encoder, the forward model and the inverse model are trained jointly with the policy, whose parameters are $\theta$, by minimizing

$$\min_{\theta, \psi_{\mathrm{I}}, \psi_{\mathrm{F}}}\; \Bigl[ -\kappa\,\mathbb{E}_{\theta}\bigl[\textstyle\sum_t r_t\bigr] + (1-\omega)\,\mathcal{L}_{\mathrm{I}} + \omega\,\mathcal{L}_{\mathrm{F}} \Bigr],$$

where $r_t = r^{\text{i}}_t + r^{\text{e}}_t$ is the sum of the intrinsic and the extrinsic reward, the expectation is over the actions the policy with parameters $\theta$ takes, $\mathcal{L}_{\mathrm{I}}$ and $\mathcal{L}_{\mathrm{F}}$ are the losses of the inverse and the forward model, $\omega$ weighs the inverse loss against the forward one and $\kappa$ weighs the policy loss against learning the reward signal. Because the encoder is trained only to predict actions, it has no incentive to represent variation that neither the agent's actions cause nor the agent is affected by, and so, as the source states, the agent receives no reward for reaching states that are inherently unpredictable. The source trains the policy with [[Asynchronous advantage actor-critic]] and uses the module both with a sparse extrinsic reward and with none.

> [!notation]
> - $s$ — a state of the environment.
> - $a$ — an action.
> - $r_t$ — the reward received at step $t$: $r_t = r^{\text{i}}_t + r^{\text{e}}_t$, the sum of the intrinsic reward $r^{\text{i}}_t$ of the module and the extrinsic reward $r^{\text{e}}_t$ of the environment, which the source says is mostly, if not always, zero.
> - $\chi$ — the feature encoder of the module: the network shared by the forward and the inverse models that maps an observation to its feature representation, of dimension $288$ in the source's architecture. The source writes it `phi`.
> - $h$ — the forward dynamics model: it maps the current features and the action to its prediction of the next features, $\hat\chi(s_{t+1}) = h(\chi(s_t), a_t; \psi_{\mathrm{F}})$. The source writes it `f`.
> - $g$ — the inverse dynamics model: it maps two consecutive observations to its prediction of the action taken between them, $\hat a_t = g(s_t, s_{t+1}; \psi_{\mathrm{I}})$.
> - $\psi_{\mathrm{I}}$, $\psi_{\mathrm{F}}$ — the parameters of the inverse model and of the forward model.
> - $\sigma_{\mathrm{I}}$ — the scaling factor of the intrinsic reward: $\sigma_{\mathrm{I}} > 0$ in the source; the source's experiments do not state its value. The source writes it `η`, which this wiki reserves for the learning rate, so this note writes $\sigma_{\mathrm{I}}$.
> - $\omega$ — the weight of the inverse-model loss against the forward-model loss in the joint objective, $0 \leq \omega \leq 1$; $0.2$ in the source's experiments. The source writes it `β`.
> - $\kappa$ — the weight of the policy loss against the losses of the two models, $\kappa > 0$; $0.1$ in the source's experiments.
> - $\mathcal{L}_{\mathrm{I}}$, $\mathcal{L}_{\mathrm{F}}$ — the loss of the inverse model, the discrepancy between the predicted and the actual action, and the loss of the forward model, $\frac{1}{2}\lVert\hat\chi(s_{t+1}) - \chi(s_{t+1})\rVert^2$.
> - $\hat a_t$, $\hat\chi$ — the prediction of the inverse model and of the forward model; a hat marks a quantity computed by a model.

```quote
In addition to inverse dynamics model, we train another neural network that takes as inputs $a_{t}$ and $\phi(s_{t})$ and predicts the feature encoding of the state at time step $t+1$, $\hat{\phi}(s_{t+1})=f\Big(\phi(s_{t}),a_{t};\theta_{F}\Big)$ where $\hat{\phi}(s_{t+1})$ is the predicted estimate of $\phi(s_{t+1})$ and the neural network parameters $\theta_{F}$ are optimized by minimizing the loss function $L_{F}$: [...] The intrinsic reward signal $r_{t}^{i}$ is computed as, $r_{t}^{i}=\frac{\eta}{2}\|\hat{\phi}(s_{t+1})-\phi(s_{t+1})\|_{2}^{2}$ where $\eta>0$ is a scaling factor. [...] We refer to this proposed curiosity formulation as Intrinsic Curiosity Module (ICM).
```

## Remarks

- The source combines the module with [[Asynchronous advantage actor-critic]] (A3C) in all of its experiments, an on-policy actor-critic method, and says the reward model can be used with a range of policy learning methods. The module itself is a reward and not a policy optimizer: `approach` and `on-policy` are filled from the agent the source trains with the module, as the catalogue's `rl-algorithm` entries are read — the properties describe the algorithm the entry belongs to, here the A3C agent of the source — and the module contributes the reward that agent maximizes.
- `world-model` is true: the forward model predicts the representation of the next observation from the current one and the action, a model of the environment's dynamics, however coarse its target.
- The module itself has no value function, keeps no step of the policy close to a previous one and subtracts no baseline from the intrinsic reward, so `value-function`, `trust-region` and `baseline` describe the agent of the source, not the module, and are left empty of the module. The source's architecture section says that a fully connected layer predicts a value function alongside the action — the A3C policy's, not the module's. `built-from` is left empty too: the module is made of the encoder and the two dynamics models alone, so no entry of the catalogue is a part of it.
- `action-space` is discrete: the source's two environments use discrete action sets, the four actions of VizDoom and the fourteen of Super Mario Bros., and its inverse model predicts among a fixed set of actions.
- The feature space is the module's design: the inverse model is trained only to predict actions, so the encoder has no incentive to represent variation that neither the agent's actions cause nor the agent is affected by, and the bonus ignores it (Sections 2.1 and 2.2). The source's experiments show that in its VizDoom setup curiosity measured in the raw observation space performs worse than in the learned feature space, which the authors ascribe to the difficulty of learning a pixel-prediction model as the number of textures increases, and that replacing the module by random noise sources reaches the goal in no run (Sections 3 and 4.1).
- The encoder, the forward model and the inverse model are trained jointly with the policy on the transitions the agent collects while it acts (Section 2.2, Eq. (7)); with no extrinsic reward, $r^{\text{e}}_t$ is zero and the agent is trained on the intrinsic reward alone (Section 4.2).
- The source writes the encoder `phi`, the forward model `f`, the inverse model `g`, the policy `π`, the policy's parameters `θ_P`, the two models' parameters `θ_I` and `θ_F`, the losses `L_I` and `L_F`, the scaling factor `η`, the loss weights `β` and `λ`, the total reward `r_t` and its two parts `r_t^i` and `r_t^e`. This note keeps `g` and the reward letters, and writes the encoder $\chi$, the forward model $h$, the models' parameters $\psi_{\mathrm{I}}$ and $\psi_{\mathrm{F}}$, the losses $\mathcal{L}_{\mathrm{I}}$ and $\mathcal{L}_{\mathrm{F}}$, the scaling factor $\sigma_{\mathrm{I}}$ and the loss weights $\omega$ and $\kappa$, because this wiki reserves the spelling rule that renames the source's `phi` to the activation $\varphi$, $f$ for the output of a model, $\theta$ for all trainable parameters as one vector, $\mathcal{L}$ for the training objective, $\eta$ for the learning rate and $\lambda$ for the penalty strength; the policy is not named, the source's `π` being the wiki's circle constant, and its parameters are the wiki's $\theta$.
- The source does not state the value of $\sigma_{\mathrm{I}}$ in its experiments; $\omega = 0.2$ and $\kappa = 0.1$ are given (Section 3, "Intrinsic Curiosity Module (ICM) architecture"). The feature dimension is $288$ in the source's architecture: four convolution layers of $32$ filters each with ELU non-linearity, followed by the fully connected heads of the two models.
- [[burda2018large]] study the same idea at scale, and compare the feature space of the prediction — pixels, random features, variational-autoencoder features and inverse-dynamics features — across $54$ environments; their formulation writes the reward as the surprisal $-\log p(\chi(x_{t+1}) \mid x_t, a_t)$ of the next representation and instantiates it as a mean-squared error ([[burda2018large]], Section 2).
- The module is not a variant of [[Random network distillation]]: the two predict different targets, the learned forward dynamics here and a fixed random network there. The two are exploration bonuses of the same family — this joining of the two notes is this note's own observation, not a claim of either source — and `variant-of` is left empty.
