---
type: result
summary: "For ResNet-20 and VGG-16 on CIFAR-10, once a forked pair is stable at the end of training, the two copies are generally linearly connected at every epoch of their training."
rigor: empirical
provenance: published
source: "[[frankle2020linear]]"
locator: "Appendix C and Figure 14"
about: ["[[Onset of linear connectivity]]", "[[Linear mode connectivity]]"]
uses: ["[[Error barrier]]", "[[Linear mode connectivity (definition)]]"]
assumes: ["[[Stochastic gradient descent with momentum]]", "[[CIFAR-10]]"]
architectures: ["[[Convolutional networks]]"]
shows: ["[[Linear mode connectivity]]"]
quantity: ["[[Error barrier]]"]
unreported: [initialization, objective]
review: draft
---

For ResNet-20 and VGG-16 on [[CIFAR-10]] trained with [[Stochastic gradient descent with momentum|SGD with momentum]], the source linearly interpolates between two copies at every epoch of training after they are forked from the same weights with different samples of SGD noise. For the unpruned networks, instability rises rapidly during training when the fork is at initialization ($k=0$), rises more slowly for larger rewinding steps $k$, and when $k$ is large enough that the networks are stable at the end of training, they are generally stable at every epoch of training; the source writes that after iteration 2000 the networks follow identical optimization trajectories modulo linear interpolation. The iterative magnitude pruning subnetworks of ResNet-20 behave the same way: when they are stable at the end of training, they are stable throughout training (Appendix C and Figure 14).

```quote
Figure 14 plots instability throughout training for ResNet-20 and VGG-16 from different rewinding iterations $k$ for both train and test error for the unpruned networks and the IMP subnetworks.
We begin with the unpruned networks.
For $k=0$ (blue line), instability increases rapidly.
In fact, it follows the same pattern as error: as the train or test error of each network decreases, the maximum possible instability increases (since instability never exceeds random guessing).
With larger values of $k$, instability increases more slowly throughout training.
When $k$ is sufficiently large that the networks are stable at the end of training, they are generally stable at every epoch of training ($k=2000$, pink line).
In other words, after iteration 2000, the networks follow identical optimization trajectories modulo linear interpolation.

The IMP subnetworks of ResNet-20 exhibit the same behavior as the unpruned network: when the network is stable at the end of training, it is stable throughout training, meaning two copies of the same network follow the same optimization trajectory up to linear interpolation.
```

## Method

The source trains two copies of ResNet-20 or VGG-16 from the same weights at each rewinding iteration $k$ with different samples of SGD noise, and at every epoch of the copies' training it linearly interpolates between their current weights, computes the error barrier at that epoch, and plots its evolution. The measurement is made for both train and test error and for the unpruned networks and the iterative magnitude pruning subnetworks. The networks and hyper-parameters are those of the source's Table 1; the source does not name the training loss or the initialization distribution, so `objective` and `initialization` are listed as unreported.

## Remarks

- The result is empirical and is about the trajectories of the copies, not only their final endpoints: after the stability step the two copies stay close along the linear interpolation throughout training.
- The source reports one qualification for the iterative magnitude pruning subnetworks of VGG-16 at rewinding iterations 500 and 1000: their instability initially spikes and then decreases, reaching zero at iteration 1000 by the end of training. It suggests that iteration 1000 may be a transition point between unstable earlier rewinding steps and stable later ones (Appendix C).
