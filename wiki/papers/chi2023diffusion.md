---
type: paper
title: "Diffusion Policy: Visuomotor Policy Learning via Action Diffusion"
authors: [Cheng Chi, Zhenjia Xu, Siyuan Feng, Eric Cousineau, Yilun Du, Benjamin Burchfiel, Russ Tedrake, Shuran Song]
year: 2024
venue: "The International Journal of Robotics Research, 44(10-11), 1684-1704 (the extended journal version of the paper presented at Robotics: Science and Systems XIX, DOI 10.15607/rss.2023.xix.026)"
arxiv: "2303.04137"
doi: "10.1177/02783649241273668"
summary: "Represents a robot visuomotor policy as a conditional denoising diffusion process over a sequence of actions, and reports an average improvement of 46.9% over the prior methods on 15 tasks of 4 manipulation benchmarks."
review: draft
---

## What it shows

- Represents a visuomotor policy as a conditional denoising diffusion process over a sequence of actions (Sections 2 and 2.3): the denoising step is conditioned on the observations, the observation features are left out of the output of the denoising process, and the policy runs in a receding-horizon scheme with the three horizons of the source, an observation horizon `T_o`, an action prediction horizon `T_p` and an action execution horizon `T_a` (Section 2.3).
- Trains the noise-prediction network by the squared error on the noise added to a demonstrated action sequence, with the denoising step drawn at random (Section 2.2, Eq. 3); the loss needs no negative samples and evaluates no normalizing constant of the action distribution, which the source gives as the reason its training is stable where the energy-based policies of implicit behaviour cloning are not (Section 4.4, Fig. 6).
- Generates an action sequence by `K` denoising iterations, read by the source as steps of a noisy gradient descent on the energy whose gradient field the network predicts, starting from a sequence of Gaussian noise (Sections 2.1 and 2.3, Eqs. 1, 2 and 4). [[Diffusion policy]] writes the same number as a formula with the index `s`, where it is declared.
- Benchmarks the policy on 15 tasks of 4 manipulation benchmarks, in simulation and on real robots, 2DoF to 6DoF actions, under the behaviour cloning formulation, and reports an average success-rate improvement of 46.9% over the prior methods (Sections 1, 5.1 and 5.2, Tables 1, 2 and 4; the average is computed in Appendix B.2).
- Expresses long-horizon multimodal action distributions and predicts action sequences whose actions are consistent over time (Sections 4.1, 4.2 and 5.2, Figs. 3 and 5).
- Finds that a position-control action space suits the policy better than a velocity one, in contrast to most behaviour-cloning work, and that the receding-horizon prediction keeps peak performance under a latency of up to 4 steps (Sections 5.3 and 5.4, Figs. 4 and 5).
- Compares two architectures, a 1D temporal CNN conditioned by feature-wise linear modulation and a time-series diffusion transformer, and three visual encoders with three training strategies for them (Sections 3.1 and 5.4, Table 5).

## Limits

The source states its own limits (Section 9): the implementation inherits the limits of behaviour cloning, and performs suboptimally when the demonstrations are inadequate; it has a higher computational cost and a higher inference latency than simpler methods such as LSTM-GMM, and the action-sequence prediction only partly mitigates this, so it may not suffice for tasks that need a high control rate. The source also names as future work reinforcement learning, to take advantage of suboptimal and negative data, and the acceleration methods that would reduce the number of inference steps.

Two further points are visible in the source rather than stated as a limit. The improvement of 46.9% is an average over tasks of the ratio of the best variant of the policy to the best baseline on that task, over the tasks the source chose (Appendix B.2), and the evaluation code had a bug that left the robomimic tasks at 22 environment initializations rather than 50 (Section 5.2, footnote). And the comparison of the visual encoders is run on a single task, the simulation square task, where the differences between the encoders are small (Section 5.4).
