---
type: definition
kind: procedure
aliases: [FedAvg, FederatedAveraging]
summary: Clients take several epochs of local SGD from a shared model each round, and a server replaces the model by their average, weighted by their numbers of examples.
axis: algorithm
source: "[[mcmahan2017communication]]"
locator: "Section 2 and Algorithm 1"
review: draft
---

**Federated averaging** (FedAvg) trains one model $\theta$ over $J$ clients that each hold a local dataset, with the server as the only place where the clients' models meet. A round of communication proceeds as follows.

1. The server selects a fraction $C$ of the clients, a set $\mathcal{S}$.
2. Each selected client $k$ starts from the server's model and takes $E$ epochs of [[Stochastic gradient descent (definition)|stochastic gradient descent]] at minibatch size $B$ over its own dataset of $n_k$ examples, and returns the model $\theta_k$ that it reached.
3. The server replaces its model by the weighted average

$$\theta \leftarrow \sum_{k \in \mathcal{S}} \frac{n_k}{\bar n} \, \theta_k, \qquad \bar n = \sum_{k \in \mathcal{S}} n_k .$$

The number of local gradient steps that a client takes in a round is $E \, n_k / B$. At $E = 1$ with the whole local dataset as one batch, a round takes one gradient step per selected client and the algorithm is federated SGD, the synchronized baseline of the source.

```quote
Once the algorithm is written this way, we can add more computation to each client by iterating the local update $w^{k}\leftarrow w^{k}-\eta\triangledown F_{k}(w^{k})$ multiple times before the averaging step. We term this approach FederatedAveraging (or FedAvg). The amount of computation is controlled by three key parameters: $C$, the fraction of clients that perform computation on each round; $E$, then number of training passes each client makes over its local dataset on each round; and $B$, the local minibatch size used for the client updates.
```

> [!notation]
> - $J$ — the number of workers.
> - $C$ — the fraction of clients selected in a round.
> - $E$ — the number of local epochs, or passes over its dataset, that a selected client makes in a round.
> - $\mathcal{S}$ — the set of clients selected in a round.
> - $\bar n$ — the total number of training examples over the clients selected in a round.

## Remarks

- The source writes the model as `w`, the number of clients as `K`, the selected set as `S_t`, and the total number of examples as `m_t`; the wiki writes $\theta$, $J$, $\mathcal{S}$ and $\bar n$, because $w$ is the weight vector of one unit here and $m$ is a width.
- The source's Algorithm 1 selects $\max(C J, 1)$ clients, so $C = 0$ still selects one client. A round with $C = 1$ and one epoch per client takes each client $n_k / B$ local steps and averages the models, which is [[Local SGD (definition)|local SGD]] with unweighted averaging when the clients have equal numbers of examples.
- How the data are partitioned over the clients is no part of the algorithm: the source distinguishes an IID partition, in which each client's dataset is a uniform random sample, from a non-IID one, in which a client may hold examples of only a few classes.
