---
type: definition
kind: procedure
family: rl-algorithm
summary: "A visuomotor policy that represents the action sequence as a conditional denoising diffusion process and generates it by Langevin steps on the learned noise-prediction field, trained from demonstrations."
axis: algorithm
source: "[[chi2023diffusion]]"
locator: "Sections 2 and 2.3, Eq. (4) and Eq. (5)"
approach:
on-policy: no
value-function: no
world-model: no
trust-region: none
baseline: none
action-space: continuous
review: draft
---

The **diffusion policy** is a visuomotor policy that is trained by behaviour cloning on demonstrated action sequences, and whose action is a sequence produced by a conditional denoising diffusion process rather than by one forward pass of a regressor. At the step $t$ of the robot it takes the last $T_{\mathrm{o}}$ steps of observations $c_t$ as conditioning and predicts the sequence $a_t$ of the next $T_{\mathrm{p}}$ actions, of which the first $T_{\mathrm{a}}$ are executed before the policy is called again. With $k$ the index of the denoising step, counted down from $N_{\mathrm{s}}$ to $0$, $a_t^k$ the sequence at that step and $\alpha_k$, $\gamma_k$ and $\varsigma_k$ the three coefficients of the noise schedule at that step, one generation of an action sequence runs the $N_{\mathrm{s}}$ steps

$$a_t^{k-1} = \alpha_k \bigl( a_t^k - \gamma_k\, \varepsilon_\theta(c_t, a_t^k, k) + \xi_k \bigr), \qquad \xi_k \sim \mathcal{N}(0, \varsigma_k^2 I), \qquad k = N_{\mathrm{s}}, \dots, 1,$$

from a sequence $a_t^{N_{\mathrm{s}}}$ of Gaussian noise, and returns $a_t^0$; the source reads the same step as one step of a noisy gradient descent on the energy whose gradient field the network predicts. The network $\varepsilon_\theta$ of parameters $\theta$ is trained on the demonstrated action sequences: with $\varepsilon$ a draw of noise of the schedule at the step $k$, drawn at random with the demonstration,

$$\mathcal{L}(\theta) = \bigl\lVert \varepsilon - \varepsilon_\theta(c_t, a_t^0 + \varepsilon, k) \bigr\rVert^2 .$$

The source gives two properties of this formulation for a robot policy. Training energy-based policies needs negative sampling to estimate an intractable normalization constant, which is known to cause training instability, whereas the network here is trained on the noise that was added to a demonstrated sequence and not on an energy, so neither the training nor the generation evaluates that constant, which the source gives as the reason its training is stable. And the diffusion process scales to a high-dimensional output space, which allows the policy to jointly infer a sequence of future actions instead of single-step actions, which the source gives as critical for encouraging temporal action consistency and for avoiding myopic planning.

> [!notation]
> - $c_t$ — the conditioning of the policy at the step $t$ of the robot: the observations of the last $T_{\mathrm{o}}$ steps, encoded by the visual encoder and, when there is one, the proprioception.
> - $a_t$ — the action sequence that the policy generates at the step $t$: $T_{\mathrm{p}}$ actions, of which the first $T_{\mathrm{a}}$ are executed before the policy is called again; $a_t^k$ is the same sequence at the denoising step $k$, $a_t^{N_{\mathrm{s}}}$ the Gaussian noise the generation starts from and $a_t^0$ the sequence it returns.
> - $T_{\mathrm{o}}$, $T_{\mathrm{p}}$, $T_{\mathrm{a}}$ — the observation horizon, the action prediction horizon and the action execution horizon: the numbers of steps of the observations taken as input, of the actions generated and of the generated actions executed before the next call.
> - $N_{\mathrm{s}}$ — the number of denoising steps that one generation of an action sequence takes; the index of the step $k$ counts down from $N_{\mathrm{s}}$ to $0$.
> - $\varepsilon_\theta$ — the noise-prediction network with parameters $\theta$: given the observations, a noisy action sequence and the denoising step, it predicts the noise that was added to a demonstrated sequence.
> - $\alpha_k$, $\gamma_k$, $\varsigma_k$ — the coefficients of the noise schedule at the denoising step $k$: the factor of the step, the step size of the noisy gradient descent, and the standard deviation of the Gaussian added at that step.
> - $\xi_k$ — the Gaussian noise added at the denoising step $k$.

```quote
We use a DDPM to approximate the conditional distribution [...] instead of the joint distribution [...] used in Janner et al. (2022a) for planning. [...] To capture the conditional distribution [...], we modify Eq 1 to: [...] The training loss is modified from Eq 3 to: [...] The exclusion of observation features [...] from the output of the denoising process significantly improves inference speed and better accommodates real-time control.
```

## Remarks

- The source writes the action sequence as `$\mathbf{A}_t$`, the observations as `$\mathbf{O}_t$`, the noise-prediction network as `$\epsilon_\theta$` and the three coefficients of the schedule as `$\alpha, \gamma, \sigma$` without an index; this note writes the sequence $a_t$, the observations $c_t$, the network $\varepsilon_\theta$ and the coefficients $\alpha_k$, $\gamma_k$, $\varsigma_k$, with the index of the denoising step made explicit, since the wiki writes vectors in lower case, gives $\sigma$ to a standard deviation of the noise of a target and gives $t$ to training time.
- The properties that the algorithm shares with behaviour cloning are its own: it learns from a fixed set of demonstrations, it fits nothing to a reward, it learns no value function and no model of the environment, and it puts no bound on a step of a policy. The source evaluates the policy "under the behavior cloning formulation" (Section 1) and names reinforcement learning as what could be done with data that demonstrations do not have (Section 9).
- The property `approach` is left empty: the source gives the algorithm no name of its own for what it learns and how. It states that the policy maps observations to actions and that its loss is a regression on demonstrations, and it sets the policy against the energy-based policies of implicit behaviour cloning, but it never says which approach of the catalogue the policy belongs to.
- The property `action-space: continuous` follows the experiments: every action the source predicts is a continuous end-effector command, of 2 to 14 dimensions in the simulation tasks and of 6 in the 6DoF pouring task (Table 3), and every task it runs is a position- or a velocity-controlled one (Table 7 and Table 8). The source states the update for a sequence of actions in a Euclidean space and nowhere restricts it, and it runs the algorithm on no discrete action.
- The properties `variant-of` and `built-from` are left empty: the source relates the policy to the energy-based policies of implicit behaviour cloning and to the diffusion planning of Janner et al. (2022a), and names no entry of this catalogue that it changes or is made of.
- The two networks of the source are the 1D temporal CNN of Janner et al. (2022b), conditioned on the observations by feature-wise linear modulation, and a transformer decoder whose action embeddings attend causally to themselves and to the previous action embeddings and reach the embedding of the observations through a multi-head cross-attention layer of each block (Section 3.1 and Fig. 2). Neither is an entry of this catalogue, written or planned, so no property names either; the visual encoder of the source, a ResNet-18 with GroupNorm trained end to end with the policy (Section 3.2), is the same.
- The denoising steps of the implementation are the iDDPM chain of Nichol and Dhariwal (2021) on the simulation benchmarks, with 100 denoising steps for training and for inference, and the DDIM sampler of Song et al. (2021), which decouples the number of steps of training from the number of steps of inference (Section 3.4). On the real-world benchmarks the source runs 100 steps for training and 16 for inference (Appendix A.4), and reports 0.1 s of inference latency on an Nvidia 3080 GPU with 100 training and 10 inference steps on the real-world Push-T task (Section 3.4). Neither sampler is an entry of this catalogue, so the note names neither.
- No figure of this wiki plots an action sequence generated by a diffusion policy, and the figures of the source that show them are not figures of this wiki, so the page shows no figure.
