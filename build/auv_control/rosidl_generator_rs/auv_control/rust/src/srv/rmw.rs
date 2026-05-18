#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



#[link(name = "auv_control__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__auv_control__srv__InjectFault_Request() -> *const std::ffi::c_void;
}

#[link(name = "auv_control__rosidl_generator_c")]
extern "C" {
    fn auv_control__srv__InjectFault_Request__init(msg: *mut InjectFault_Request) -> bool;
    fn auv_control__srv__InjectFault_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<InjectFault_Request>, size: usize) -> bool;
    fn auv_control__srv__InjectFault_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<InjectFault_Request>);
    fn auv_control__srv__InjectFault_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<InjectFault_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<InjectFault_Request>) -> bool;
}

// Corresponds to auv_control__srv__InjectFault_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct InjectFault_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub thruster_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub fault_factor: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub fault_type: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub ramp_seconds: f64,

}



impl Default for InjectFault_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !auv_control__srv__InjectFault_Request__init(&mut msg as *mut _) {
        panic!("Call to auv_control__srv__InjectFault_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for InjectFault_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { auv_control__srv__InjectFault_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { auv_control__srv__InjectFault_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { auv_control__srv__InjectFault_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for InjectFault_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for InjectFault_Request where Self: Sized {
  const TYPE_NAME: &'static str = "auv_control/srv/InjectFault_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__auv_control__srv__InjectFault_Request() }
  }
}


#[link(name = "auv_control__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__auv_control__srv__InjectFault_Response() -> *const std::ffi::c_void;
}

#[link(name = "auv_control__rosidl_generator_c")]
extern "C" {
    fn auv_control__srv__InjectFault_Response__init(msg: *mut InjectFault_Response) -> bool;
    fn auv_control__srv__InjectFault_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<InjectFault_Response>, size: usize) -> bool;
    fn auv_control__srv__InjectFault_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<InjectFault_Response>);
    fn auv_control__srv__InjectFault_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<InjectFault_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<InjectFault_Response>) -> bool;
}

// Corresponds to auv_control__srv__InjectFault_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct InjectFault_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub accepted: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for InjectFault_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !auv_control__srv__InjectFault_Response__init(&mut msg as *mut _) {
        panic!("Call to auv_control__srv__InjectFault_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for InjectFault_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { auv_control__srv__InjectFault_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { auv_control__srv__InjectFault_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { auv_control__srv__InjectFault_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for InjectFault_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for InjectFault_Response where Self: Sized {
  const TYPE_NAME: &'static str = "auv_control/srv/InjectFault_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__auv_control__srv__InjectFault_Response() }
  }
}






#[link(name = "auv_control__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__auv_control__srv__InjectFault() -> *const std::ffi::c_void;
}

// Corresponds to auv_control__srv__InjectFault
#[allow(missing_docs, non_camel_case_types)]
pub struct InjectFault;

impl rosidl_runtime_rs::Service for InjectFault {
    type Request = InjectFault_Request;
    type Response = InjectFault_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__auv_control__srv__InjectFault() }
    }
}


