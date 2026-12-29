use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use ipnetwork::{IpNetwork, IpNetworkError, Ipv4Network, Ipv6Network};

#[test]
fn ipv6_addresses_reject_ipv4_netmasks() {
    let addresses = [
        "2001:db8::1".parse::<IpAddr>().unwrap(),
        "::ffff:192.0.2.1".parse::<IpAddr>().unwrap(),
    ];
    let masks = [
        Ipv4Addr::UNSPECIFIED,
        Ipv4Addr::new(255, 255, 255, 0),
        Ipv4Addr::BROADCAST,
    ];

    for address in addresses {
        for mask in masks {
            assert_eq!(
                IpNetwork::with_netmask(address, IpAddr::V4(mask)),
                Err(IpNetworkError::InvalidPrefix),
                "IPv6 address {address} must reject IPv4 mask {mask}",
            );
        }
    }
}

#[test]
fn ipv4_addresses_reject_ipv6_netmasks() {
    let address = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));
    let masks = [
        Ipv6Addr::UNSPECIFIED,
        Ipv6Addr::new(0xffff, 0xff00, 0, 0, 0, 0, 0, 0),
        Ipv6Addr::new(0xffff, 0xffff, 0, 0, 0, 0, 0, 0),
        Ipv6Addr::from(u128::MAX),
    ];

    for mask in masks {
        assert_eq!(
            IpNetwork::with_netmask(address, IpAddr::V6(mask)),
            Err(IpNetworkError::InvalidPrefix),
            "IPv4 address {address} must reject IPv6 mask {mask}",
        );
    }
}

#[test]
fn ipv4_same_family_netmasks_preserve_address_and_prefix() {
    let address = Ipv4Addr::new(192, 0, 2, 1);
    let cases = [
        (Ipv4Addr::UNSPECIFIED, 0),
        (Ipv4Addr::new(255, 255, 255, 0), 24),
        (Ipv4Addr::BROADCAST, 32),
    ];

    for (mask, prefix) in cases {
        let network = IpNetwork::with_netmask(IpAddr::V4(address), IpAddr::V4(mask)).unwrap();
        assert_eq!(network.ip(), IpAddr::V4(address));
        assert_eq!(network.prefix(), prefix);
        assert_eq!(network.mask(), IpAddr::V4(mask));
        assert_eq!(
            network,
            IpNetwork::V4(Ipv4Network::with_netmask(address, mask).unwrap()),
        );
    }
}

#[test]
fn ipv6_same_family_netmasks_preserve_address_and_prefix() {
    let address = "2001:db8::1".parse::<Ipv6Addr>().unwrap();
    let cases = [
        (Ipv6Addr::UNSPECIFIED, 0),
        (Ipv6Addr::new(0xffff, 0xff00, 0, 0, 0, 0, 0, 0), 24),
        (Ipv6Addr::new(0xffff, 0xffff, 0, 0, 0, 0, 0, 0), 32),
        (
            Ipv6Addr::new(0xffff, 0xffff, 0xffff, 0xffff, 0, 0, 0, 0),
            64,
        ),
        (Ipv6Addr::from(u128::MAX), 128),
    ];

    for (mask, prefix) in cases {
        let network = IpNetwork::with_netmask(IpAddr::V6(address), IpAddr::V6(mask)).unwrap();
        assert_eq!(network.ip(), IpAddr::V6(address));
        assert_eq!(network.prefix(), prefix);
        assert_eq!(network.mask(), IpAddr::V6(mask));
        assert_eq!(
            network,
            IpNetwork::V6(Ipv6Network::with_netmask(address, mask).unwrap()),
        );
    }
}

#[test]
fn same_family_noncontiguous_netmasks_remain_invalid() {
    let cases = [
        (
            IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)),
            IpAddr::V4(Ipv4Addr::new(255, 0, 255, 0)),
        ),
        (
            IpAddr::V6("2001:db8::1".parse().unwrap()),
            IpAddr::V6(Ipv6Addr::new(0xffff, 0, 0xffff, 0, 0, 0, 0, 0)),
        ),
    ];

    for (address, mask) in cases {
        assert_eq!(
            IpNetwork::with_netmask(address, mask),
            Err(IpNetworkError::InvalidPrefix),
        );
    }
}
