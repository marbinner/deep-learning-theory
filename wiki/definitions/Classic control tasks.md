---
type: definition
kind: object
family: environment
summary: "Simple physics simulations from the history of reinforcement learning — cart-pole, mountain car, acrobot and pendulum — with continuous state observations and discrete or continuous actions, used as quick evaluations of new algorithms."
axis: data
source: "[[towers2024gymnasium]]"
locator: "Section 3.1"
action-space: [discrete, continuous]
observation: state
multi-agent:
reward:
review: draft
---

**Classic control tasks** are simple physics simulations, originally inspired by textbooks or historic reinforcement learning research, that [[towers2024gymnasium]] group as the classic control family of Gymnasium's catalogue of environments: cart-pole, acrobot, mountain car and pendulum. The four give a continuous observation space — the state of the simulated physics — and either discrete or continuous actions, and their reward structures are simplistic, with small observation and action spaces, so the family serves as quick and simple evaluations for new algorithm implementations. Mountain Car is the notable exception: it is often difficult to solve without a deliberate exploration mechanism, because of its sparse rewards.

```quote
Originally inspired by textbooks or historic RL research, Cartpole, Acrobot, Mountain Car, and Pendulum are simple physics simulations that provide easy testing environments with continuous observation spaces and either discrete or continuous actions. These environments tend to serve well as quick and simple evaluations for new algorithm implementations due to their simplistic reward structures and small observation and action spaces. A notable exception is Mountain Car, which is often difficult to solve without a deliberate exploration mechanism due to its sparse rewards.
```

## Remarks

- The family is a group of four tasks, not a single environment, and the source names each task by the name it uses in the text: Cartpole, Acrobot, Mountain Car, Pendulum. The Gymnasium library implements them under the names CartPole-v1, Acrobot-v1, MountainCar-v0, MountainCarContinuous-v0 and Pendulum-v1, with Mountain Car Continuous the continuous-action variant of Mountain Car, so both action types occur within the group.
- The paper leaves every detail of the four tasks out: no reward formula, termination rule or reset range for any single environment, and the source of each task's original paper is not named. The note says nothing beyond what [[towers2024gymnasium]] states, and each task would need its own entry or citation to say more.
- The paper does not say whether the tasks are single-agent, and the catalogue entry leaves `multi-agent` empty; the paper gives rewards as "simplistic reward structures" with Mountain Car's being sparse, and that is not one of the two values of `reward`, so the entry leaves `reward` empty too.