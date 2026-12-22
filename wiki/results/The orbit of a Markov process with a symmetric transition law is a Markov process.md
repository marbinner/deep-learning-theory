---
type: result
summary: "If the transition law of a Markov process commutes with a group action, the process that records only the orbit of the state is again a Markov process, with a transition law given by that of the full process."
rigor: proved
kind: theorem
provenance: published
source: "[[liao2009decomposition]]"
locator: "Theorem 1; proof in Section 2"
assumes: ["[[Transition law that commutes with a group action]]"]
uses: ["[[Orbit of a group action on the parameter space]]"]
independent-of: [target, architecture, initialization, objective, regime]
about: ["[[Closure of training on a small state]]", "[[Symmetries of the loss landscape]]"]
review: draft
---

Let $\theta_t$ be a Markov process with right-continuous paths on a manifold on which a Lie group $G$ acts, and let its [[Transition law that commutes with a group action|transition law commute with the action]]. Let a submanifold meet every orbit of $G$ in exactly one point, and let $q(\theta)$ be the point in which it meets the orbit of $\theta$. Then $q(\theta_t)$ is a Markov process on the submanifold, and for every bounded continuous function $g$ on it

$$\mathbb{E}\bigl[ g(q(\theta_{t+s})) \mid \theta_\tau, \, \tau \le t \bigr] = \mathbb{E}\bigl[ g(q(\theta_s)) \mid \theta_0 = q(\theta_t) \bigr] .$$

The future of the orbit depends on the present orbit, and not on where in the orbit the state is.

```quote
$y_{t}=J(x_{t})$ is a Markov process in $Y$ with transition semigroup $Q_{t}$ given by

$$Q_{t}f(y)=P_{t}(f\circ J)(y),\ \ \ \ y\in Y\ \ {\rm and}\ \ f\in C_{b}(Y).$$
```

> [!notation]
> - $G$ — a group that acts on the states of the process.
> - $q$ — the map that sends a state to the chosen point of its orbit.
> - $g$ — a bounded continuous function of the orbit.
> - $s$ — a length of time.
> - $\tau$ — a time up to $t$.

## Proof

Section 2 of the source, in two lines. Given the past, the left side is a function of the present state $\theta_t$. Move $\theta_t$ to $q(\theta_t)$ by an element of $G$. The transition law is unchanged by the move, and so is $q$.

## Remarks

- The theorem is about general Markov processes, and the source does not mention learning. The same two lines work for a chain in discrete time, as a run of SGD on fresh samples is.
- The new state is the orbit. Its dimension is that of the parameter space less that of a typical orbit, so a small group gives a large state. The theorem does not say that the state is small, or that it is the smallest one that closes.
- The process on orbits does not in general determine the law of the full process (Section 2 of the source).
- The transition law has to commute with the group exactly. The source has no version for a law that nearly does.
