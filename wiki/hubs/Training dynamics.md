---
type: hub
aliases: [Training dynamics of neural networks]
summary: What path does training take through weight space and function space, and what does that path select?
symbol: '\theta_t'
---

Knowing that training converges says little about which of the many solutions it converges to, or what happens on the way. This hub covers the regimes a network can train in, the models in which the trajectory can be solved exactly, the effects of large learning rates and of gradient noise, and the distinct phases that real training runs pass through.

## Regimes of training

- [[Lazy and rich regimes]] — two ends of a spectrum: weights barely move and the model stays linear, or features change substantially.
- [[Lazy training]] — the scaling under which a network behaves as its linearization around initialization.
- [[Neural tangent kernel]] — the kernel that governs gradient descent on a network in the infinite-width, lazy limit.
- [[Linearized networks]] — wide networks evolve as models that are linear in their parameters.
- [[Mean-field limit]] — the infinite-width scaling in which features move, with training described as a flow over the distribution of neurons.
- [[Parametrizations and scaling limits]] — how the width scalings chosen for initialization and learning rates decide which limit is reached.
- [[Maximal update parametrization]] — the scaling in which every layer learns features in the infinite-width limit.
- [[Kernel alignment during training]] — the tangent kernel of a finite network rotates towards the target early in training.
- [[Finite-width corrections]] — perturbative expansions in inverse width around the infinite-width limits.
- [[Two-timescale training]] — training the layers at widely separated rates, where the fast layer stays at its optimum and the slow one follows a reduced dynamics.
- [[Mean-field Langevin dynamics]] — noisy gradient descent on a wide two-layer network as a flow on distributions with an entropy term, for which convergence can be made quantitative.

## Solvable gradient-flow dynamics

- [[Learning dynamics of deep linear networks]] — exact solutions in which the singular modes of the data are learned one after another.
- [[Saddle-to-saddle dynamics]] — from small initialization, training jumps between saddles and adds one unit of complexity at each jump.
- [[Balancedness and conservation laws]] — quantities that gradient flow conserves because of symmetries of the parametrization.
- [[Online learning dynamics in teacher-student models]] — closed equations for the order parameters of one-pass SGD, with plateaus and specialization.
- [[Effective dynamics of summary statistics]] — in high dimension a few overlaps and norms follow a closed equation under SGD, momentum, Adam and Muon, for a stated number of steps.

## Large learning rates

- [[Edge of stability]] — in full-batch training the sharpness rises until it reaches two over the learning rate and then hovers there.
- [[Progressive sharpening]] — curvature tends to increase during training for as long as training is stable.
- [[Catapult mechanism]] — a learning rate above the stability threshold at initialization makes the loss spike and the curvature drop.
- [[Self-stabilization]] — the mechanism by which gradient descent at the edge of stability limits its own sharpness.
- [[Implicit gradient regularization]] — finite step sizes make gradient descent follow a modified loss that penalizes large gradients.
- [[Central flow]] — a differential equation for the time-averaged path of gradient descent at the edge of stability.
- [[Effective learning rate of scale-invariant networks]] — with normalization the norm of the weights sets the step that is actually taken, and weight decay and the learning rate settle into an equilibrium.

## Stochasticity

- [[SGD noise]] — the structure of minibatch gradient noise: its scale, its covariance and its dependence on the loss.
- [[Stochastic differential equation approximations of SGD]] — continuous-time models of SGD and the conditions under which they are valid.
- [[Implicit regularization of SGD]] — how gradient noise biases training towards flatter solutions.
- [[Heavy-tailed gradient noise]] — the claim that SGD noise is heavy-tailed, and the evidence for and against it.
- [[Batch size and learning rate scaling]] — the ratio of learning rate to batch size as the quantity that sets the noise scale.
- [[Weight averaging]] — averaging iterates along the trajectory, and why it finds wider solutions.
- [[Label noise and implicit regularization]] — training with noisy labels as a source of gradient noise that drives the weights towards flatter minima.
- [[Stochastic collapse]] — gradient noise attracts training to invariant sets of parameter space that correspond to simpler subnetworks.
- [[Escape from minima under SGD]] — how long stochastic gradient descent stays in a basin, by the basin's width, the noise and the learning rate.

## Phases of training

- [[Early phase of training]] — the first epochs decide much of the outcome: critical periods, rapid kernel change and the onset of linear mode connectivity.
- [[Simplicity-to-complexity learning order]] — networks fit simple functions first and add complexity as training proceeds.
- [[Spectral bias]] — low-frequency components of the target are learned before high-frequency ones.
- [[Abrupt transitions in training]] — long plateaus followed by sudden drops in loss, as a capability switches on.
- [[Grokking]] — generalization that arrives long after the training data has been fitted.
- [[Neural collapse]] — late in training, the last-layer features of each class collapse onto the vertices of a symmetric simplex.
- [[Loss spikes and training instability]] — sudden rises of the loss in large-scale training, their causes and remedies.
- [[Attention entropy collapse]] — attention distributions that become nearly one-hot and stall training.
- [[Slingshot mechanism]] — cyclic phase transitions of the last-layer norm under adaptive optimizers late in training.
- [[Coherent gradients]] — the gradients of similar examples add up and those of idiosyncratic examples do not, offered as the reason why training finds patterns before it memorizes.
