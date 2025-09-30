use postgres::config::{ChannelBinding, LoadBalanceHosts, SslMode, TargetSessionAttrs};
use std::{net::IpAddr, ops::Deref, time::Duration};
use tokio_postgres::Config;

#[cfg(unix)]
use std::path::Path;

#[allow(dead_code)]
pub struct PostgresConfig {
    pub(crate) inner: Config,
    pub(crate) pool_size: usize,
}

#[allow(dead_code)]
impl PostgresConfig {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the connection pool size.
    ///
    /// Defaults to 16.
    pub fn pool_size(&mut self, pool_size: usize) -> &mut Self {
        self.pool_size = pool_size;

        self
    }

    /// Sets the user to authenticate with.
    ///
    /// Defaults to the user executing this process.
    pub fn username(&mut self, user: impl Into<String>) -> &mut Self {
        self.inner.user(user);

        self
    }

    /// Sets the password to authenticate with.
    pub fn password<T>(&mut self, password: T) -> &mut Self
    where
        T: AsRef<[u8]>,
    {
        self.inner.password(password);
        self
    }

    /// Sets the name of the database to connect to.
    ///
    /// Defaults to the user.
    pub fn database(&mut self, dbname: impl Into<String>) -> &mut Self {
        self.inner.dbname(dbname);
        self
    }

    /// Sets command line options used to configure the server.
    pub fn options(&mut self, options: impl Into<String>) -> &mut Self {
        self.inner.options(options);
        self
    }

    /// Sets the value of the `application_name` runtime parameter.
    pub fn application_name(&mut self, application_name: impl Into<String>) -> &mut Self {
        self.inner.application_name(application_name);
        self
    }

    /// Sets the SSL configuration.
    ///
    /// Defaults to `prefer`.
    pub fn ssl_mode(&mut self, ssl_mode: SslMode) -> &mut Self {
        self.inner.ssl_mode(ssl_mode);
        self
    }

    /// Adds a host to the configuration.
    ///
    /// Multiple hosts can be specified by calling this method multiple times, and each will be tried in order. On Unix
    /// systems, a host starting with a `/` is interpreted as a path to a directory containing Unix domain sockets.
    /// There must be either no hosts, or the same number of hosts as hostaddrs.
    pub fn host(&mut self, host: impl Into<String>) -> &mut Self {
        self.inner.host(host);
        self
    }

    /// Adds a Unix socket host to the configuration.
    ///
    /// Unlike `host`, this method allows non-UTF8 paths.
    #[cfg(unix)]
    pub fn host_path<T>(&mut self, host: T) -> &mut Self
    where
        T: AsRef<Path>,
    {
        self.inner.host_path(host);
        self
    }

    /// Adds a hostaddr to the configuration.
    ///
    /// Multiple hostaddrs can be specified by calling this method multiple times, and each will be tried in order.
    /// There must be either no hostaddrs, or the same number of hostaddrs as hosts.
    pub fn hostaddr(&mut self, hostaddr: IpAddr) -> &mut Self {
        self.inner.hostaddr(hostaddr);
        self
    }

    /// Adds a port to the configuration.
    ///
    /// Multiple ports can be specified by calling this method multiple times. There must either be no ports, in which
    /// case the default of 5432 is used, a single port, in which it is used for all hosts, or the same number of ports
    /// as hosts.
    pub fn port(&mut self, port: u16) -> &mut Self {
        self.inner.port(port);
        self
    }

    /// Sets the timeout applied to socket-level connection attempts.
    ///
    /// Note that hostnames can resolve to multiple IP addresses, and this timeout will apply to each address of each
    /// host separately. Defaults to no limit.
    pub fn connect_timeout(&mut self, connect_timeout: Duration) -> &mut Self {
        self.inner.connect_timeout(connect_timeout);
        self
    }

    /// Sets the TCP user timeout.
    ///
    /// This is ignored for Unix domain socket connections. It is only supported on systems where
    /// TCP_USER_TIMEOUT is available and will default to the system default if omitted or set to 0;
    /// on other systems, it has no effect.
    pub fn tcp_user_timeout(&mut self, tcp_user_timeout: Duration) -> &mut Self {
        self.inner.tcp_user_timeout(tcp_user_timeout);
        self
    }

    /// Controls the use of TCP keepalive.
    ///
    /// This is ignored for Unix domain socket connections. Defaults to `true`.
    pub fn keepalives(&mut self, keepalives: bool) -> &mut Self {
        self.inner.keepalives(keepalives);
        self
    }

    /// Sets the amount of idle time before a keepalive packet is sent on the connection.
    ///
    /// This is ignored for Unix domain sockets, or if the `keepalives` option is disabled. Defaults to 2 hours.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn keepalives_idle(&mut self, keepalives_idle: Duration) -> &mut Self {
        self.inner.keepalives_idle(keepalives_idle);
        self
    }

    /// Sets the time interval between TCP keepalive probes.
    /// On Windows, this sets the value of the tcp_keepalive struct’s keepaliveinterval field.
    ///
    /// This is ignored for Unix domain sockets, or if the `keepalives` option is disabled.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn keepalives_interval(&mut self, keepalives_interval: Duration) -> &mut Self {
        self.inner.keepalives_interval(keepalives_interval);
        self
    }

    /// Sets the maximum number of TCP keepalive probes that will be sent before dropping a connection.
    ///
    /// This is ignored for Unix domain sockets, or if the `keepalives` option is disabled.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn keepalives_retries(&mut self, keepalives_retries: u32) -> &mut Self {
        self.inner.keepalives_retries(keepalives_retries);
        self
    }

    /// Sets the requirements of the session.
    ///
    /// This can be used to connect to the primary server in a clustered database rather than one of the read-only
    /// secondary servers. Defaults to `Any`.
    pub fn target_session_attrs(&mut self, target_session_attrs: TargetSessionAttrs) -> &mut Self {
        self.inner.target_session_attrs(target_session_attrs);
        self
    }

    /// Sets the channel binding behavior.
    ///
    /// Defaults to `prefer`.
    pub fn channel_binding(&mut self, channel_binding: ChannelBinding) -> &mut Self {
        self.inner.channel_binding(channel_binding);
        self
    }

    /// Sets the host load balancing behavior.
    ///
    /// Defaults to `disable`.
    pub fn load_balance_hosts(&mut self, load_balance_hosts: LoadBalanceHosts) -> &mut Self {
        self.inner.load_balance_hosts(load_balance_hosts);
        self
    }
}

impl Default for PostgresConfig {
    fn default() -> Self {
        Self {
            inner: Config::default(),
            pool_size: 16,
        }
    }
}

impl Deref for PostgresConfig {
    type Target = Config;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

// impl FromEnv for PostgresConfig {
//     type Error = PostgresError;

//     fn from_env() -> Result<Self, self::PostgresError> {
//         let mut default = Self::default();

//         if let Ok(pool_size) = env_usize("PG_POOL_SIZE") {
//             default.pool_size(pool_size);
//         }

//         if let Ok(username) = env_str("PG_USERNAME") {
//             default.username(username);
//         }

//         if let Ok(password) = env_str("PG_PASSWORD") {
//             default.password(password);
//         }

//         if let Ok(database) = env_str("PG_DATABASE") {
//             default.database(database);
//         }

//         if let Ok(host) = env_str("PG_HOST") {
//             default.host(host);
//         }

//         if let Ok(port) = env_u16("PG_PORT") {
//             default.port(port);
//         }

//         Ok(default)
//     }
// }
