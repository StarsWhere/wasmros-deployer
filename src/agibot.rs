//! Closed contracts for managed AgiBot X2 endpoints.
pub const NAMESPACE: &str = "uwvm_ros_v2.platform_extension.agibot.v1";
pub const CODEC: &str = "agibot.codec";
pub const VERSIONS: &[&str] = &["0.8.1","0.8.2","0.9.0","1.0.0","1.1.0"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    pub key: &'static str,
    pub operation: &'static str,
    pub digest: [u8;32],
}
include!("agibot_routes.rs");
include!("agilex_routes.rs");
include!("booster_routes.rs");
include!("boston_dynamics_routes.rs");
include!("clearpath_routes.rs");
include!("deep_robotics_routes.rs");
include!("dobot_routes.rs");
include!("doosan_routes.rs");
include!("elephant_routes.rs");
include!("fanuc_routes.rs");
include!("flexiv_routes.rs");
include!("fourier_routes.rs");
include!("franka_routes.rs");
include!("hello_robot_routes.rs");
include!("kinova_routes.rs");
include!("kuka_routes.rs");
include!("remaining_routes.rs");

pub fn find_extra_by_namespace(ns: &str) -> Option<&'static PlatformSpec> {
    EXTRA_PLATFORMS.iter().find(|p| p.namespace == ns)
}
pub fn find_extra_by_codec(codec: &str) -> Option<&'static PlatformSpec> {
    EXTRA_PLATFORMS.iter().find(|p| p.codec == codec)
}
pub fn find_extra_by_op(op: &str) -> Option<&'static PlatformSpec> {
    EXTRA_PLATFORMS.iter().find(|p| op.starts_with(p.op_prefix))
}
pub const BOOSTER_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.booster.v1";
pub const BOSTON_DYNAMICS_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.boston_dynamics.v1";
pub const CLEARPATH_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.clearpath.v1";
pub const DEEP_ROBOTICS_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.deep_robotics.v1";
pub const DOBOT_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.dobot.v1";
pub const DOOSAN_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.doosan.v1";
pub const ELEPHANT_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.elephant.v1";
pub const FANUC_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.fanuc.v1";
pub const FLEXIV_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.flexiv.v1";
pub const FOURIER_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.fourier.v1";
pub const FRANKA_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.franka.v1";
pub const HELLO_ROBOT_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.hello_robot.v1";
pub const KINOVA_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.kinova.v1";
pub const KUKA_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.kuka.v1";
pub const BOOSTER_CODEC: &str = "booster.codec";
pub const BOSTON_DYNAMICS_CODEC: &str = "boston_dynamics.codec";
pub const CLEARPATH_CODEC: &str = "clearpath.codec";
pub const DEEP_ROBOTICS_CODEC: &str = "deep_robotics.codec";
pub const DOBOT_CODEC: &str = "dobot.codec";
pub const DOOSAN_CODEC: &str = "doosan.codec";
pub const ELEPHANT_CODEC: &str = "elephant.codec";
pub const FANUC_CODEC: &str = "fanuc.codec";
pub const FLEXIV_CODEC: &str = "flexiv.codec";
pub const FOURIER_CODEC: &str = "fourier.codec";
pub const FRANKA_CODEC: &str = "franka.codec";
pub const HELLO_ROBOT_CODEC: &str = "hello_robot.codec";
pub const KINOVA_CODEC: &str = "kinova.codec";
pub const KUKA_CODEC: &str = "kuka.codec";
pub const BOOSTER_DEFAULT: &str = "ros2@0.0.0";
pub const BOSTON_DYNAMICS_DEFAULT: &str = "spot-sdk@5.0.1";
pub const CLEARPATH_DEFAULT: &str = "jazzy@2.7.0";
pub const DEEP_ROBOTICS_DEFAULT: &str = "drdds@1.1.0";
pub const DOBOT_DEFAULT: &str = "ros2-v4@4.6.5";
pub const DOOSAN_DEFAULT: &str = "jazzy@1.1.0";
pub const ELEPHANT_DEFAULT: &str = "humble@0.0.0";
pub const FANUC_DEFAULT: &str = "jazzy@2.5.0";
pub const FLEXIV_DEFAULT: &str = "jazzy@2.1.0";
pub const FOURIER_DEFAULT: &str = "aurora@4.1.1";
pub const FRANKA_DEFAULT: &str = "ros2@3.6.1";
pub const HELLO_ROBOT_DEFAULT: &str = "stretch4-jazzy@0.2.0";
pub const KINOVA_DEFAULT: &str = "ros2-jazzy@0.2.6";
pub const KUKA_DEFAULT: &str = "iiqka-os2@2.0.0";
pub const AGILEX_NAMESPACE: &str = "uwvm_ros_v2.platform_extension.agilex.v1";
pub const AGILEX_CODEC: &str = "agilex.codec";
pub const AGILEX_DEFAULT: &str = "scout_ros@0.3.3";

impl Route {
    pub fn find(key: &str) -> Option<&'static Self> {
        [ROUTES, AGILEX_ROUTES, BOOSTER_ROUTES, BOSTON_DYNAMICS_ROUTES, CLEARPATH_ROUTES, DEEP_ROBOTICS_ROUTES, DOBOT_ROUTES, DOOSAN_ROUTES, ELEPHANT_ROUTES, FANUC_ROUTES, FLEXIV_ROUTES, FOURIER_ROUTES, FRANKA_ROUTES, HELLO_ROBOT_ROUTES, KINOVA_ROUTES, KUKA_ROUTES]
            .into_iter()
            .chain(EXTRA_PLATFORMS.iter().map(|p| p.routes))
            .find_map(|rows| rows.binary_search_by_key(&key, |r| r.key).ok().map(|index| &rows[index]))
    }
    pub fn extra_platform(&self) -> Option<&'static PlatformSpec> { find_extra_by_op(self.operation) }
    pub fn is_booster(&self) -> bool { self.operation.starts_with("booster.") }
    pub fn is_boston_dynamics(&self) -> bool { self.operation.starts_with("boston_dynamics.") }
    pub fn is_clearpath(&self) -> bool { self.operation.starts_with("clearpath.") }
    pub fn is_deep_robotics(&self) -> bool { self.operation.starts_with("deep_robotics.") }
    pub fn is_dobot(&self) -> bool { self.operation.starts_with("dobot.") }
    pub fn is_doosan(&self) -> bool { self.operation.starts_with("doosan.") }
    pub fn is_elephant(&self) -> bool { self.operation.starts_with("elephant.") }
    pub fn is_fanuc(&self) -> bool { self.operation.starts_with("fanuc.") }
    pub fn is_flexiv(&self) -> bool { self.operation.starts_with("flexiv.") }
    pub fn is_fourier(&self) -> bool { self.operation.starts_with("fourier.") }
    pub fn is_franka(&self) -> bool { self.operation.starts_with("franka.") }
    pub fn is_hello_robot(&self) -> bool { self.operation.starts_with("hello_robot.") }
    pub fn is_kinova(&self) -> bool { self.operation.starts_with("kinova.") }
    pub fn is_kuka(&self) -> bool { self.operation.starts_with("kuka.") }
    pub fn is_agilex(&self) -> bool { self.operation.starts_with("agilex.") }
    pub fn namespace(&self) -> &'static str {
        if let Some(p) = self.extra_platform() { return p.namespace; }
        if self.is_kuka() { KUKA_NAMESPACE } else if self.is_kinova() { KINOVA_NAMESPACE } else if self.is_hello_robot() { HELLO_ROBOT_NAMESPACE } else if self.is_franka() { FRANKA_NAMESPACE } else if self.is_fourier() { FOURIER_NAMESPACE } else if self.is_flexiv() { FLEXIV_NAMESPACE } else if self.is_fanuc() { FANUC_NAMESPACE } else if self.is_elephant() { ELEPHANT_NAMESPACE } else if self.is_doosan() { DOOSAN_NAMESPACE } else if self.is_dobot() { DOBOT_NAMESPACE } else if self.is_deep_robotics() { DEEP_ROBOTICS_NAMESPACE } else if self.is_clearpath() { CLEARPATH_NAMESPACE } else if self.is_boston_dynamics() { BOSTON_DYNAMICS_NAMESPACE } else if self.is_booster() { BOOSTER_NAMESPACE } else if self.is_agilex() { AGILEX_NAMESPACE } else { NAMESPACE }
    }
    pub fn selected_in(&self, vm: &crate::manifest::Process) -> bool {
        if let Some(p) = self.extra_platform() {
            return self.release() == vm.extra_platform_versions.get(p.id).map(String::as_str).unwrap_or(p.default_release);
        }
        self.release() == if self.is_kuka() { vm.kuka_version.as_deref().unwrap_or(KUKA_DEFAULT) } else if self.is_kinova() { vm.kinova_version.as_deref().unwrap_or(KINOVA_DEFAULT) } else if self.is_hello_robot() { vm.hello_robot_version.as_deref().unwrap_or(HELLO_ROBOT_DEFAULT) } else if self.is_franka() { vm.franka_version.as_deref().unwrap_or(FRANKA_DEFAULT) } else if self.is_fourier() { vm.fourier_version.as_deref().unwrap_or(FOURIER_DEFAULT) } else if self.is_flexiv() { vm.flexiv_version.as_deref().unwrap_or(FLEXIV_DEFAULT) } else if self.is_fanuc() { vm.fanuc_version.as_deref().unwrap_or(FANUC_DEFAULT) } else if self.is_elephant() { vm.elephant_version.as_deref().unwrap_or(ELEPHANT_DEFAULT) } else if self.is_doosan() { vm.doosan_version.as_deref().unwrap_or(DOOSAN_DEFAULT) } else if self.is_dobot() { vm.dobot_version.as_deref().unwrap_or(DOBOT_DEFAULT) } else if self.is_deep_robotics() { vm.deep_robotics_version.as_deref().unwrap_or(DEEP_ROBOTICS_DEFAULT) } else if self.is_clearpath() { vm.clearpath_version.as_deref().unwrap_or(CLEARPATH_DEFAULT) } else if self.is_boston_dynamics() { vm.boston_dynamics_version.as_deref().unwrap_or(BOSTON_DYNAMICS_DEFAULT) } else if self.is_booster() { vm.booster_version.as_deref().unwrap_or(BOOSTER_DEFAULT) }
                          else if self.is_agilex() { vm.agilex_version.as_deref().unwrap_or(AGILEX_DEFAULT) }
                          else { vm.aimdk_version.as_deref().unwrap_or("1.0.0") }
    }
    pub fn grant(&self, alias: &str) -> String {
        format!("driver/{alias}/{}",self.key)
    }
    pub fn release(&self) -> &'static str { self.key.split(':').next().unwrap() }
}
