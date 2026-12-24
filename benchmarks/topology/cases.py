"""Build synthetic workloads with no captured data or external project dependencies."""


class System:
    def __init__(self):
        self.nodes, self.edges, self.groups = [], [], []

    def node(self, name, parent=None):
        self.nodes.append(dict(id=name, width=96, height=40, **({"parent": parent} if parent else {})))

    def link(self, a, b):
        self.edges.append(dict(source=a, target=b))

    def document(self):
        return dict(nodes=self.nodes, edges=self.edges, groups=self.groups)


def sockets(count, reverse=False):
    g = System()
    g.node("send")
    g.node("owner")
    for i in range(count):
        s = f"ch{i}"
        g.node(s)
        g.link("send", s)
        g.link("owner", s)
        g.link(s, "owner")
    if reverse:
        for edge in g.edges:
            edge["source"], edge["target"] = edge["target"], edge["source"]
    return g.document()


def machine(count):
    """A host with two domains, four workers, shared memory and network channels."""
    g = System()
    g.groups = [dict(id="host"), dict(id="g0", parent="host"), dict(id="g1", parent="host")]
    for i in range(4):
        domain, app = f"g{i//2}", f"app{i}"
        g.groups.append(dict(id=app, parent=domain))
        g.node(f"p{i}", app)
        for j in range(2):
            g.node(f"t{2*i+j}", app)
        g.node(f"cpu{i}", domain)
        g.node(f"dev{i}", domain)
        g.link(f"dev{i}", f"cpu{i}")
        g.link(f"t{2*i}", f"dev{i}")
        g.link(f"t{2*i+1}", f"cpu{i}")
    g.node("shared", "host")
    for i in range(4):
        g.link(f"p{i}", "shared")
    for i in range(3):
        g.node(f"m{i}", "host")
        g.link(f"m{i}", f"cpu{i}")
        g.link(f"m{i}", f"cpu{i+1}")
    for i in range(count):
        s = f"ch{i}"
        g.node(s, "app3")
        g.link("t0", s)
        g.link("t7", s)
        g.link(s, "t7")
    for _ in range(3):
        g.link("cpu0", "cpu0")
    g.link("p0", "p1")
    g.link("p0", "p1")
    g.link("p1", "p0")
    return g.document()


def membership(count):
    """Neighboring resources share domains. Three sets intersect near the center."""
    g = System()
    sets = []
    for i in range(count):
        g.node(f"cpu{i}")
    for i in range(0,count,4):
        sets.append(dict(id=f"pool{i//4}",members=[f"cpu{k}" for k in range(i,min(count,i+5))]))
    sets.append(dict(id="local",members=["cpu2","cpu3","cpu4"]))
    return dict(g.document(),view=dict(memberships=sets))


def resources(count, counters=False):
    g = System()
    g.groups = [dict(id="rack"), dict(id="l",parent="rack"), dict(id="r",parent="rack")]
    for i in range(count-1):
        g.node(f"unit{i}", "l" if i%2==0 else "r")
    if counters:
        g.node("sink", "rack")
        for i in range(count-1):
            for _ in range(3):
                g.link(f"unit{i}", f"unit{i}")
            g.link(f"unit{i}", "sink")
        return g.document()
    g.node("mem")
    users = [f"unit{i}" for i in range(count-1)]
    for name in users:
        g.link(name,"mem")
    return dict(g.document(),view=dict(shared=[dict(id="mem",members=users)]))


def aggregate(count):
    doc = sockets(count)
    doc["view"] = dict(aggregates=[dict(id="channels",members=[f"ch{i}" for i in range(count)],
                                       width=124,height=44)])
    return doc


def pipeline():
    """A small network for inspecting both fan directions."""
    g = System()
    for name in ["source","router","A","B","C","D","E","F","merge","sink"]:
        g.node(name)
    g.link("source","router")
    for name in "ABCDEF":
        g.link("router",name)
        g.link(name,"merge")
    g.link("merge","sink")
    return g.document()
