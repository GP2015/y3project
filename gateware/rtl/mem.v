module mem (
    input wire clk,
    input wire resetn,

    input wire mem_valid,
    input wire [31:0] mem_addr,
    input wire [31:0] mem_wdata,
    input wire [3:0] mem_wstrb,
    output wire mem_ready,
    output reg [31:0] mem_rdata,

    output wire [15:0] LED,
    input wire [15:0] SW,
    output wire [7:0] SEG,
    output wire [7:0] DIG,
    output reg M_CLK,
    input wire M_DATA,
    output wire M_LRSEL
);
    wire rom_select = (mem_addr <= 32'h0001_FFFF);
    wire ram_select = (mem_addr >= 32'h0002_0000 && mem_addr <= 32'h0003_FFFF);
    wire led_select = (mem_addr == 32'h1000_0000);
    wire switches_select = (mem_addr == 32'h1000_0004);
    wire seven_seg_select = (mem_addr == 32'h1000_0008);
    wire mic_select = (mem_addr == 32'h1000_0010 || mem_addr == 32'h1000_0014);

    wire rom_enable = mem_valid && rom_select;
    wire ram_enable = mem_valid && ram_select;
    wire led_enable = mem_valid && led_select;
    wire switches_enable = mem_valid && switches_select;
    wire mic_enable = mem_valid && mic_select;
    wire seven_seg_enable = mem_valid && seven_seg_select;

    wire [31:0] rom_rdata;
    wire [31:0] ram_rdata;
    wire [31:0] switch_rdata;
    wire [31:0] mic_rdata;

    rom u_rom (
        .enable(rom_enable),
        .addr  (mem_addr[16:2]),
        .rdata (rom_rdata)
    );

    ram u_ram (
        .clk(clk),
        .enable(ram_enable),
        .addr(mem_addr[16:2]),
        .wdata(mem_wdata),
        .wstrb(mem_wstrb),
        .rdata(ram_rdata)
    );

    leds u_leds (
        .clk(clk),
        .resetn(resetn),
        .enable(led_enable),
        .wdata(mem_wdata[15:0]),
        .wstrb(mem_wstrb[1:0]),
        .LED(LED)
    );

    switches u_switches (
        .enable(switches_enable),
        .rdata(switch_rdata),
        .SW(SW)
    );

    seven_seg u_seven_seg (
        .clk(clk),
        .resetn(resetn),
        .enable(seven_seg_enable),
        .wdata(mem_wdata[15:0]),
        .wstrb(mem_wstrb[1:0]),
        .SEG(SEG),
        .DIG(DIG)
    );

    mic u_mic (
        .clk(clk),
        .resetn(resetn),
        .enable(mic_enable),
        .rdata(mic_rdata),
        .check_ready(mem_addr[2]),
        .M_CLK(M_CLK),
        .M_DATA(M_DATA),
        .M_LRSEL(M_LRSEL)
    );

    assign mem_ready = mem_valid;

    always @* begin
        if (rom_select) mem_rdata = rom_rdata;
        else if (ram_select) mem_rdata = ram_rdata;
        else if (switches_select) mem_rdata = switch_rdata;
        else if (mic_select) mem_rdata = mic_rdata;
        else mem_rdata = 32'b0;
    end
endmodule
