# Device Control Connector

Every device on the _re-powered_ platform has the same connector. It doesn't matter whether you want to connect a sensor, motor, controller, hub or whatever. All are electrically compatible and the protocol ensures, that every combination is sound - as long as the topology is correct.

The **device control connector** is comparable to USB: it carries enough power to activate the device and provides data channels to communicate with them. There are 4 wires: 2 for power supply and 2 for communication.

This connector has to be distinguished from the [Device Power Connector](device_power_connector.md) which carries the power to drive high power devices (e.g. most motors) and has only two wires.

## Topology

[_Topology_](https://en.wikipedia.org/wiki/Network_topology) is about how the devices shall be wired together, how communication flows and how to address the devices (also called "[**nodes**](https://en.wikipedia.org/wiki/Network_topology#Nodes)"). The collection of all devices is called a **network** (the abstract name is "**graph**"). This chapter only covers the _physical topology_ - there's also a logical (software and protocol) view which is related but technically independent.

_re-powered_ networks use the [**tree topology**](https://en.wikipedia.org/wiki/Tree_structure) (more specific an [ordered tree](https://en.wikipedia.org/wiki/Tree_(graph_theory)#Ordered_tree)). A **central controller** is connected to the devices it directly controls. Each of these devices (typically hubs/port expanders), can be connected to other devices and so forth. Most simple builds will likely use a single root controller which directly connects to all devices in the network - thus forming a "[star topology](https://en.wikipedia.org/wiki/Network_topology#Star)".

Each device has exactly one **control input port** and may have any number of **control output ports**. The root's input port it typically left unconnected and most devices (motors, sensors) don't have any output ports. A hub/port expander typically has multiple output ports.

While it's technically possible to create loops by connecting multiple output ports together, this is an error. The electronics of the connected nodes shall be protected against these mistakes for at least a brief period of time, without being damaged.

## Electrical Characteristics

### Connector

The connectors and sockets to be used are **4-pin [JST-XH](JST-XH)**. They're rated for 3 A, come with a pitch of 2.5 mm (distance between the pins' centers) and are easily available from various sources.

### Socket

**control output port**:

1. 🟥 +5 V - provides low power supply
2. ⬛ GND - common ground
3. 🟧 TX - transmit data
4. ⬜ RX - receive data

**control input port**:

1. 🟥 +5 V - receives low power supply
2. ⬛ GND - common ground
3. ⬜ RX - receive data
4. 🟧 TX - transmit data

The colors merely help to identify which pins get connected to which.

### Wires

1. 🟥 +5 V - low power supply voltage; 
2. ⬛ GND - common ground
3. ⬜🟧 RX/TX - data transmission in one direction
4. 🟧⬜ TX/RX - data transmission in the other direction

The colors are a merely a suggestion, if you decide to manufacture them on your own. Ready-made cables usually have different colors. RX/TX will swap roles when connected in reverse, so it doesn't really matter and they may even have the same color.

The power supply may carry up to 3 A (2 A continuous) which is given when using [22 AWG wires](https://en.wikipedia.org/wiki/American_wire_gauge#Tables_of_AWG_wire_sizes).

The RX/TX wires only have handle well below 100 mA in cases where they're being shortened.
