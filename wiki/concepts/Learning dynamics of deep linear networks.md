---
type: concept
summary: "Exact solutions in which the singular modes of the data are learned one after another."
home:
  - "[[Feature learning]]"
  - "[[Training dynamics]]"
prerequisites: ["[[Gradient descent]]"]
frameworks: []
models: ["[[Deep linear network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> In a deep linear network the weights follow nonlinear gradient flow although the network computes a linear map, and with the right initialization each singular mode of the input-output correlation matrix grows along an exact sigmoid whose speed is set by its singular value.

A [[deep linear network]] computes $f(x;\theta) = W^{(L)} \cdots W^{(1)} x$, which is a linear map, so depth buys it no expressive power. What depth does change is the dynamics: the training loss is a polynomial of degree $2L$ in the weights and is not convex, and its gradient flow can be solved exactly for the right initialization. [[saxe2013exact]] solved it for whitened inputs and for initializations aligned with the singular vectors of the data, and the solutions describe the behaviour this page is about: the network learns the singular modes of its training data one after another, strongest first, with long plateaus and sharp transitions between them. The same solutions decide which map the network ends up with, and they carry over to the test error of a network trained on noisy data ([[lampinen2019analytic]]). Saxe et al. compare the solutions with a simulation of a network with tanh activations on the same task, and find that it reproduces some of the same qualitative behaviour.

## Intuition

Write the input-output correlation matrix of the training set as $C = \sum_\alpha s_\alpha u_\alpha v_\alpha^\top$. Each term is one association in the data: an input direction $v_\alpha$, the output direction $u_\alpha$ that it predicts, and a strength $s_\alpha$. In a three-layer network each association is carried by a pair of weight vectors, one from the input direction into the hidden units and one from the hidden units to the output direction; that pair is the [[connectivity mode]] of the association, and the product of its two halves is the strength the network has learned for it.

The two halves of a mode cooperate and different modes compete. Within a mode, each half pulls the other to grow, so that the product is driven towards $s_\alpha$. Between modes, the input half of one is pushed away from the output halves of the others, so that the network is driven to a state in which the modes are orthogonal. Saxe et al. write the loss in these variables as the squared distance of each product from its singular value plus the sum of the squared overlaps between the halves of different modes; the products make each mode's growth nonlinear, and the overlaps couple the modes to each other.

A mode that starts small grows slowly at first, because its rate is proportional to its own strength, and then saturates: on a logarithmic scale its strength is a plateau followed by a sharp rise. Since the loss is the sum of the squared errors of the modes, it falls as one mode after another makes its transition, which is what produces the long plateaus and rapid drops in training error that the source reports for these networks.

The flow also has a constant of motion: the difference between the squared lengths of the two halves of a mode does not change with time, so the pair moves along a hyperbola towards the hyperbola of fixed points on which the product equals the singular value. The fixed point is reached only in the limit of infinite time, which is why the curve approaches its final value instead of arriving at it.

## The smallest model that shows it

Take a three-layer network, $L = 2$, with one singular mode of strength $s_\alpha$, whitened inputs, and a decoupled initialization in which the two halves of the mode are equal. Then the mode is two numbers, the lengths of its two vectors, both along one direction in the hidden layer, and they obey

$$\frac{\mathrm{d}}{\mathrm{d}t} \bigl\lVert a^\alpha_t \bigr\rVert = \eta \, \bigl\lVert \beta^\alpha_t \bigr\rVert \bigl(s_\alpha - \rho_\alpha(t)\bigr) , \qquad \frac{\mathrm{d}}{\mathrm{d}t} \bigl\lVert \beta^\alpha_t \bigr\rVert = \eta \, \bigl\lVert a^\alpha_t \bigr\rVert \bigl(s_\alpha - \rho_\alpha(t)\bigr) .$$

Their product, which is the strength $\rho_\alpha(t) = \lVert a^\alpha_t \rVert \lVert \beta^\alpha_t \rVert$, obeys

$$\frac{\mathrm{d}}{\mathrm{d}t} \rho_\alpha(t) = 2\eta \, \rho_\alpha(t) \bigl(s_\alpha - \rho_\alpha(t)\bigr) ,$$

whose solution is the sigmoid of the previous section. The conservation law is visible here: $\lVert a^\alpha_t \rVert^2 - \lVert \beta^\alpha_t \rVert^2$ is constant, so the pair moves along a hyperbola towards the point where $\rho_\alpha = s_\alpha$.

Take $s_\alpha = 1$, $\eta = 0.1$ and an initial strength $\rho_\alpha(0) = 10^{-3}$. The strength reaches half of its final value at

$$t = \frac{1}{2\eta s_\alpha} \log \frac{\rho_\alpha(t)\,\bigl(s_\alpha - \rho_\alpha(0)\bigr)}{\rho_\alpha(0)\,\bigl(s_\alpha - \rho_\alpha(t)\bigr)} = \frac{1}{0.2} \log \frac{0.5 \times 0.999}{0.001 \times 0.5} \approx 35 \text{ iterations} ,$$

and then takes about as long again to cover the second half of the way. Halving $s_\alpha$ doubles the time up to the logarithm, which is the content of [[The learning time of a singular mode is inversely proportional to its singular value]].

This smallest model already shows the sigmoid, the plateau and the conservation law, but not the competition between modes, because the decoupled initialization removes it, and not the learning of the singular vectors themselves, because the initialization gives them. The exact results below keep these two assumptions; how much of the picture survives without them is the subject of the later sections.

## Formal statement

The exact solution needs two assumptions: the inputs are [[whitened inputs|whitened]], and the initial weights are aligned with the singular vectors of the data ([[decoupled initialization]]). Under them the gradient flow splits into one independent system per singular mode, and each mode's strength is known in closed form.

![[Gradient flow on a three-layer linear network decouples into one system per singular mode]]

The time a mode takes is set by its singular value, and a mode with twice the singular value is learned in about half the time. The learning curve of each mode is a sigmoid, so the modes are learned one after another rather than all at once.

![[The learning time of a singular mode is inversely proportional to its singular value]]

The order is the order of the singular values, and it can be made precise for a student that starts with the singular vectors of the data already.

![[Singular modes of a deep linear network are learned in order of decreasing singular value]]

The end point of the dynamics is not arbitrary: with a hidden layer narrower than the input and the output, the only stable fixed points are the truncation of the input-output correlation matrix to its $m$ strongest modes.

![[A three-layer deep linear network learns the best rank-m approximation of its input-output correlation matrix]]

For a network of arbitrary depth the same change of variables works when the initial weights at every layer are aligned with the data, and the mode strength then obeys a scalar equation whose exponent depends on the depth.

![[The strength of a singular mode in a deep linear network obeys a scalar equation that depends on depth]]

## Evidence and limits

Depth. At a fixed learning rate the equation above gives a learning time that falls with depth, but a deep network needs a smaller rate to remain stable, and the source estimates the largest useful rate as falling in proportion to the depth and to the square of the singular value. With a rate scaled that way, the excess learning time of a very deep network over a three-layer one is finite.

![[Learning time in a deep linear network stays finite as depth grows]]

The prediction that depth need not slow learning is made for initializations that put the network on the decoupled submanifold. Among the random initializations the source compares on MNIST, an orthogonal one behaves in that way and a scaled Gaussian one, which preserves the norm of back-propagated gradients, does not.

![[A random orthogonal initialization gives learning times that do not grow with depth]]

Convergence. The exact solutions describe the gradient flow on a special submanifold, and in particular they presuppose that the modes do not compete. A separate analysis proves that gradient descent on a deep linear network reaches the global minimum at a linear rate from initializations that are only approximately balanced and that start far enough from every rank-deficient map.

![[Gradient descent on a deep linear network converges at a linear rate under approximate balancedness and a deficiency margin]]

Generalization. The same mode dynamics, combined with a random matrix description of how a low-rank teacher's modes appear in noisy data, gives the test error as a function of training time. The signal modes are learned first and lower the test error; the noise modes are learned later and raise it again.

![[Test error in a deep linear network falls and then rises as the modes of the data are learned]]

Limits. Every theoretical result above is for whitened inputs, for the squared error, and for gradient flow or gradient descent without momentum, weight decay or stochasticity; the sources say so. The MNIST experiment above uses the raw input correlation matrix, which is not whitened: the source checks that it is approximately task-aligned, and its Appendix E extends the solutions to that case. The exact solutions need initializations aligned with the data, and the sources report that small random initializations approximate them rather than obeying them. The network is linear, so nothing here is a statement about how a nonlinear network represents a function; the source reports that a nonlinear network reproduces the qualitative picture, plateaus and transitions included, on the task it tried, and the analytic theory of generalization is asymptotic in the input and output dimensions. The convergence guarantee is about reaching the global minimum and says nothing about the order in which the modes are learned, and conversely the exact solutions say nothing about whether the trajectory converges from an initialization they do not cover.

## Relation to other ideas

The conservation law $a^2 - b^2$ is one of the quantities that a product of matrices conserves because of its rescaling symmetry, which the wiki collects under [[Balancedness and conservation laws]]. The convergence guarantee above needs a different property of a product of weight matrices, that they stay close to having equal singular values ([[Approximate balancedness]]).

The stable fixed point is a selection among the maps the architecture can represent: among the matrices of the given rank, the network ends at the one closest to the correlation matrix of the data, with no penalty term telling it to. Selections of this kind are collected under [[Implicit bias of gradient descent]], and the low rank of the learned map is the subject of [[Low-rank bias]].

The order in which the modes are learned, largest singular value first, is an ordering imposed by the data. Other orderings that training shows are described on [[Spectral bias]], which is about the frequency content of the target, and on [[Simplicity-to-complexity learning order]], which is about the complexity of the function learned. The plateaus and sudden drops that the sum of the sigmoids produces are the phenomenon described on [[Abrupt transitions in training]].

The exact solutions describe a regime in which the weights move by amounts that change the learned map. The opposite limit, in which a network stays close to its linearization at initialization and is governed by a kernel that does not change, is the subject of [[Neural tangent kernel]] and of [[Lazy and rich regimes]].

The dynamics of this page are those of a linear network. A different exact account of plateaus, in which training from a small initialization jumps between saddles and adds one unit of complexity at each jump, is the subject of [[Saddle-to-saddle dynamics]].
