#![no_std]
use meridian_provider::home_provider::{Device, Ledger, Provider};
pub fn direct<L:Ledger,D:Device>(l:L,d:D)->Provider<L,D>{ Provider::new(l,d) }
