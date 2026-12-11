---
type: definition
kind: procedure
family: rl-algorithm
aliases: [RND]
summary: "An exploration bonus that is the error of a predictor network in matching a fixed randomly initialized target network, larger where the predictor has seen few similar observations."
axis: algorithm
source: "[[burda2019exploration]]"
locator: "Section 2.2, with Sections 2.3 and 2.4"
approach: policy-gradient
on-policy: true
value-function: true
world-model: false
trust-region: clipping
action-space: [discrete]
review: draft
---

**Random network distillation** (RND) is an exploration bonus for reinforcement learning: a fixed, randomly initialized network $f(\cdot;\theta_0)$ maps an observation to an embedding, a predictor network $\hat f(\cdot;\theta)$ is trained by gradient descent to reproduce that embedding on the observations the agent has visited, and the squared error of the prediction is the intrinsic reward that is added to the environment's reward. With $x_t$ the observation reached at step $t$, $\theta$ the parameters of the predictor, and $z_t$ the intrinsic reward, the bonus is

$$z_t = \lVert \hat f(x_t;\theta) - f(x_t;\theta_0) \rVert^2,$$

and the predictor is trained to minimize the expected squared error $\mathbb{E}\lVert \hat f(x;\theta) - f(x;\theta_0) \rVert^2$ over the observations it is trained on. The bonus can be added to the reward of any reinforcement-learning algorithm; the source combines it with [[Proximal policy optimization]], fits the intrinsic and extrinsic returns with two value heads and separate discount factors, and divides the intrinsic reward by a running estimate of the standard deviation of the intrinsic returns.

> [!notation]
> - $z_t$ — the intrinsic reward at step $t$: the exploration bonus of the observation reached.
> - $\hat f$ — the predictor network: it maps an observation to an embedding, has trainable parameters $\theta$, and is trained to match the target network $f(\cdot;\theta_0)$, whose parameters are drawn once at random and held fixed.

```quote
This paper introduces a different approach where the prediction problem is randomly generated. This involves two neural networks: a fixed and randomly initialized target network which sets the prediction problem, and a predictor network trained on data collected by the agent. The target network takes an observation to an embedding $f:\mathcal{O}\to\mathbb{R}^{k}$ and the predictor neural network $\hat{f}:\mathcal{O}\to\mathbb{R}^{k}$ is trained by gradient descent to minimize the expected MSE $\|\hat{f}({\textnormal{x}};\theta)-f({\textnormal{x}})\|^{2}$ with respect to its parameters $\theta_{\hat{f}}$. This process distills a randomly initialized neural network into a trained one. The prediction error is expected to be higher for novel states dissimilar to the ones the predictor has been trained on.
```

## Remarks

- The properties describe the algorithm that the source combines the bonus with, PPO: the source says that an exploration bonus can be used with any RL algorithm by modifying the rewards (Appendix A.1) and that RND can be used with any policy optimization algorithm (Section 1), and all of its experiments use PPO. `trust-region` is `clipping`, from PPO's clip range $[0.9,1.1]$ in Table 5. `baseline` is left empty: the source fits two value heads but does not state what is subtracted from the return as a baseline.
- The experiments are on Atari games (Sections 1 and 3.6); the action space of those games, as the platform that provides them states it, is the 18 discrete actions of the console's joystick ([[bellemare2013arcade]], Section 2.2); that is the ground for `action-space: discrete`.
- The target network is fixed and can be chosen deterministic and inside the model class of the predictor, so the bonus does not have the stochasticity and model-misspecification sources of prediction error; the stochasticity of a forward-dynamics target is what produces the source's noisy-TV problem (Section 2.2.1).
- In the experiments the intrinsic reward is divided by a running estimate of the standard deviation of the intrinsic returns, and the observations of the target and predictor networks are whitened by their running mean and standard deviation and clipped to $[-5,5]$ (Section 2.4, Table 4). The extrinsic discount is $0.999$ and the intrinsic discount is $0.99$ (Table 5).
- The source writes the target network `f`, the predictor `\hat f`, the predictor's parameters `\theta_{\hat f}`, the observation `x` in the definition and `s_{t+1}` in the pseudo-code, and the intrinsic and extrinsic rewards `i_t` and `e_t`. This note writes the predictor's parameters $\theta$, the observation $x_t$ as the input of the two networks, and the target's parameters $\theta_0$ for their value at initialization.
