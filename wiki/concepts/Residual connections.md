---
type: concept
summary: "Why skip connections make very deep networks trainable."
home:
  - "[[Architectures]]"
  - "[[Optimization]]"
prerequisites: ["[[Stochastic gradient descent (definition)]]"]
frameworks: []
models: []
explains: []
status: contested
review: draft
---

> [!claim]
> A layer that adds its own input to what it computes gives a stack of layers a path along which its input reaches its output untouched, and deep networks built of such layers train where plain networks of the same depth do not.

**Residual connections** are the extra paths of [[Residual connection|residual networks]]: a path that carries the input of a stack of layers straight to its output, where the two are added. [[he2016deep]] introduced them with the observation they answer, the degradation problem: a plain convolutional network of 34 layers trains to a higher error than a plain network of 18 on ImageNet ([[A plain convolutional network of 34 layers has a higher training error than one of 18 on ImageNet]]), and the plain convolutional networks of 20, 32, 44 and 56 layers on CIFAR-10 show a higher training error when going deeper, although in each case the shallower network is inside the function class of the deeper one ([[Deep plain convolutional networks show a degradation problem]]). Adding a parameter-free shortcut to every pair of layers removes that difficulty and turns the rise of error with depth into a fall, at the same depth, width and number of parameters ([[Identity shortcuts beat plain convolutional networks of the same depth and size on ImageNet]], [[Identity shortcuts beat plain networks of the same depth and size]]). The connection is the standard shortcut of the plain and residual convolutional networks of [[he2016deep]], and [[srivastava2015highway]] replaces it by a learned gate; the limit in which a stack of such blocks becomes a step of a continuous flow is the subject of [[Neural ODEs|Neural ordinary differential equations]].

What is settled here is the measurement, not the reason. Nothing in the sources is a theorem: [[he2016deep]] states no result and leaves the cause of the degradation to future work, and its own account of why the reformulation helps is a hypothesis. On what the connection does to the geometry of the loss the two measurements that bear on it disagree, and this page records both.

## Intuition

Take a stack of layers that is meant to compute a mapping $\mu$ of its input, and suppose that for the task at hand the mapping is close to the identity: the stack has little to change. A plain stack has to produce that mapping out of its nonlinear layers alone, which [[he2016deep]] supposes is harder than writing the difference $\mu(x) - x$ and adding it to the identity; the paper offers this as a hypothesis, not as a result (Section 3.1). A residual stack is asked instead for the difference $\mu(x) - x$, and it hands that difference to the identity, which is already there. If the wanted mapping is the identity, the difference is zero and the weights of the stack are driven towards zero instead of towards a composition that happens to be the identity.

This is a change of coordinates in the space of functions, and [[he2016deep]] offers it as a preconditioner rather than as a proof: "if identity mappings are optimal, the solvers may simply drive the weights of the multiple nonlinear layers toward zero to approach identity mappings" (Section 3.1). Two measurements support it. In the trained residual networks the response of each layer — the standard deviation of its output after batch normalization and before its nonlinearity — is smaller than in the plain network of the same depth, and smaller still in the deeper residual networks ([[The responses of the residual functions of a trained residual network are small]]). And the deeper residual networks train to a lower error, which the plain ones do not reach at the same depth.

> [!intuition] The connection is a path, not a layer
> The shortcut adds no parameter and no computation, so the residual network and the plain network it is built from have the same depth, the same width and the same number of parameters. What changes is only which function of those parameters the network computes, and so what the optimizer has to find.

## The smallest model that shows it

The wiki holds no toy model of this idea, and the sources offer no exact setting for it: a single block with a shortcut is a stack of two or three layers of the network, and the claim is about what happens when such blocks are stacked deep enough that a plain stack stops training. What can be written down is the block, and it is worth writing down because the whole comparison rests on it.

Let a stack of layers have weights $\theta$ and compute $F(x;\theta)$ on its input $x$, and let the block add its input to that output before the activation $\varphi$:

$$y = \varphi\bigl(F(x;\theta) + x\bigr) .$$

> [!notation]
> - $J_F$ — the Jacobian of the residual function $F$ with respect to its input.

Three consequences follow at once, and each is a property of the block rather than of the data. The block computes the identity exactly when $F(\cdot;\theta)$ is zero, so a solution that leaves the signal untouched is a point of parameter space that the weights can reach by shrinking, and not one they have to build out of nonlinear layers. Its derivative with respect to $x$ is $\varphi' \, (J_F + I)$, so the identity contributes an additive term to every path through the block. And, since $F$ holds two or three layers in the networks of [[he2016deep]] while the shortcut holds none, the two networks being compared have the same number of parameters; [[he2016deep]] reports that a residual function of a single layer, which makes the block $y = W^{(1)}\varphi(x) + x$, shows no advantage (Section 3.2).

Nothing here is a statement about training. It says what the block computes; whether the optimizer finds a better solution of it is what the sources measure below.

## Formal statement

The connection itself is a definition, of the object the rest of this page is about.

![[Residual connection]]

What the sources establish is empirical, in four steps. First, the difficulty that the connection answers, on ImageNet and on CIFAR-10:

![[A plain convolutional network of 34 layers has a higher training error than one of 18 on ImageNet]]

![[Deep plain convolutional networks show a degradation problem]]

Then what the connection does to the same networks, at the same depth, width and number of parameters:

![[Identity shortcuts beat plain convolutional networks of the same depth and size on ImageNet]]

![[Identity shortcuts beat plain networks of the same depth and size]]

And how far the same architecture can be pushed once the difficulty is gone, on the data set where the sources ran it five times and reported a spread:

![[A 1202-layer residual network fits CIFAR-10 without optimization difficulty]]

A gate that learns how much of the input to carry through eases the same difficulty on the data set its own source tried, at depths a plain fully connected network does not reach:

![[Highway networks of up to 100 layers train where plain ones do not]]

And the explanation that the source of the connection offers for it is a conjecture, filed as one:

![[Deep plain networks have exponentially low convergence rates]]

The conjecture states no mechanism. In the simplest network without shortcuts, a deep linear network of width one, gradient descent provably needs a number of steps exponential in the depth, both from a random start and from a start near one; the wiki files both theorems as supportive of the conjecture:

![[Gradient descent on a deep linear network of width one from a random start needs a number of steps exponential in the depth]]

![[Gradient descent on a deep linear network of width one from a near-identity start needs a number of steps exponential in the depth]]

## Evidence and limits

> [!contested]
> [[li2018visualizing]] report that residual connections keep the loss surface of a deep network benign as depth grows, and that the same network without its shortcuts turns chaotic ([[Removing the shortcuts of a residual network makes its loss surface chaotic at depth]]). [[ghorbani2019investigation]] estimate the whole spectrum of the Hessian of a Resnet-32 with and without residual connections and find that in the network with them every eigenvalue contracts towards zero, so that on that measure the Hessian without the connections is the smoother of the two ([[Residual connections contract the whole Hessian spectrum towards zero]]). Both are measurements on one architecture each, at one point of one training run, and the two measure different quantities, on the wiki's reading; neither paper says the two can both hold.

**Where the measurement is solid.** [[he2016deep]] reports the degradation problem on [[ImageNet]] and on [[CIFAR-10]], in each case as a training error that rises with depth while the shallower network is a special case of the deeper one, which rules out overfitting as the cause; [[srivastava2015highway]] reports the same rise of the training error with depth for plain fully connected networks on MNIST, without the argument from the solution space and without the word "degradation". The gain from the shortcut is measured on the same pairs of networks, at matched depth, width and parameter count, with one training schedule per configuration; on CIFAR-10 [[he2016deep]] runs the 110-layer network five times and reports a mean of $6.61\%$ with a standard deviation of $0.16$. Every one of these numbers is an observation of one run at one schedule, and no source reports a confidence interval for the ImageNet comparison.

**Where the explanation is not.** [[he2016deep]] states no theorem. Its account of why the reformulation helps is that it is easier to push a residual towards zero than to fit an identity with a stack of nonlinear layers, and the evidence it offers is the size of the learned residual functions ([[The responses of the residual functions of a trained residual network are small]]) — a picture, not a measurement of a mechanism. Its account of why the plain network fails is a conjecture: exponentially low convergence rates, which the paper says will be studied in the future. The paper rules out vanishing gradients by argument, from the presence of batch normalization and the norms of the backward gradients, and it does not measure a rate. The theorems that bear on the conjecture are the two above, which prove a convergence time exponential in the depth for gradient descent on a network of width one, from a random start and from a start near one: the wiki files them as supportive of the conjecture, without testing it in the setting the conjecture names.

**Where the two measurements disagree.** The two results above are not about the same quantity. A section of the loss surface in a plane through a trained minimum says how the loss looks along the directions towards other minima; the spectrum of the Hessian at one iterate says where the curvatures sit. Both papers are careful about their own picture: [[li2018visualizing]] computes the minimum and maximum eigenvalues of the Hessian on its planes and finds that the convex-looking regions have negative eigenvalues of insignificant size relative to the positive ones, and [[ghorbani2019investigation]] says of its whole section that it cannot conclusively prove or refute even a single hypothesis within its space constraints. That the two measurements can be reconciled is the wiki's reading, not a claim of either paper: neither states that its picture and the other's can both hold.

**What none of it says.** Every statement here is on image classification with convolutional networks trained by stochastic gradient descent with momentum, on MNIST, CIFAR-10 and ImageNet. [[he2016deep]] and [[li2018visualizing]] report batch normalization and a weight decay for their networks; [[ghorbani2019investigation]] trains its networks with batch normalization, says nothing about weight decay, and also measures networks whose normalization it removes on purpose; [[srivastava2015highway]] reports neither normalization nor weight decay for the MNIST comparison it makes. None is at [[No explicit regularization]]. The initialization is not reported beyond the schemes the sources adopt from earlier work; the depth, the width and the number of parameters of every network are in the papers, but no source states a regime — the depths, widths and sample sizes together with the schedules — as a condition of what it reports. The gate of [[srivastava2015highway]] is learned, so a highway layer can sit between a plain layer and a pass-through, which its source says it never reaches exactly. [[he2016deep]] notes that highway networks "have not demonstrated accuracy gains with extremely increased depth (e.g., over 100 layers)"; [[srivastava2015highway]] reaches 100 layers on MNIST and reports that a similar 900-layer highway network on CIFAR-100, at 80 epochs and still training, had shown no signs of optimization difficulties, without reporting its accuracy (Section 1, Section 3.1).

## Relation to other ideas

The connection is one answer to the question the [[Optimization]] hub asks: what makes a deep network trainable at all. The other answer is the conditioning of the layers, which is what [[Normalization layers]] and [[Vanishing and exploding gradients]] are about; [[he2016deep]] itself separates them, by showing that the degradation problem persists once normalized initialization and batch normalization are in place.

The limit of the block, in which the stack of layers becomes a step of a flow, is the subject of [[Neural ODEs|Neural ordinary differential equations]]. What is proved about trained residual networks as their depth and width grow is on the page [[Infinite-depth limits]]. A different route to the same architecture is width: [[li2018visualizing]] report that the wider models have loss landscapes with no noticeable chaotic behaviour, and that skip connections dramatically widen the minimizer.

What the connection does to the curvature of the loss is a question about the [[Hessian spectrum]], and this page adds one measurement to it: the spectrum of a residual network contracts towards zero next to the same network without its shortcuts, and batch normalization keeps it free of the large isolated eigenvalues that a plain network develops ([[Batch normalisation keeps the Hessian free of large outliers]]). Neither paper asks whether the two effects are separable; that question is the wiki's.
